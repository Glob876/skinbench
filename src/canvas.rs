use std::collections::VecDeque;
use std::path::Path;

use crate::i18n::Language;
use crate::skin_model::{
    box_uv_bounds, convert_64x32_to_64x64, find_face_at_uv, generate_mannequin_skin,
    mirror_pixel_x, FaceUvRect, SkinLayer, SkinModelType,
};

pub const SKIN_SIZE: u32 = 64;
const MAX_HISTORY: usize = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintTool {
    Brush,
    Eraser,
    Bucket,
    Line,
    Rectangle,
    Shade,
    Eyedropper,
    Selection,
}

impl PaintTool {
    pub fn label(self, lang: Language) -> &'static str {
        match lang {
            Language::En => match self {
                Self::Brush => "Brush",
                Self::Eraser => "Eraser",
                Self::Bucket => "Bucket",
                Self::Line => "Line",
                Self::Rectangle => "Rectangle",
                Self::Shade => "Shade / Noise",
                Self::Eyedropper => "Eyedropper",
                Self::Selection => "Selection",
            },
            Language::Ru => match self {
                Self::Brush => "Кисть",
                Self::Eraser => "Ластик",
                Self::Bucket => "Заливка",
                Self::Line => "Линия",
                Self::Rectangle => "Прямоугольник",
                Self::Shade => "Тон / Шум",
                Self::Eyedropper => "Пипетка",
                Self::Selection => "Выделение",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushShape {
    Square,
    Circle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BucketMode {
    Connected,
    Face,
    Element,
    GlobalColor,
}

impl BucketMode {
    pub fn label(self, lang: Language) -> &'static str {
        match lang {
            Language::En => match self {
                Self::Connected => "Region",
                Self::Face => "Face",
                Self::Element => "Element",
                Self::GlobalColor => "Global Color",
            },
            Language::Ru => match self {
                Self::Connected => "Область",
                Self::Face => "Грань",
                Self::Element => "Элемент",
                Self::GlobalColor => "Весь цвет",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadeMode {
    Lighten,
    Darken,
    Noise,
}

impl ShadeMode {
    pub fn label(self, lang: Language) -> &'static str {
        match lang {
            Language::En => match self {
                Self::Lighten => "Lighten",
                Self::Darken => "Darken",
                Self::Noise => "Noise",
            },
            Language::Ru => match self {
                Self::Lighten => "Осветлить",
                Self::Darken => "Затемнить",
                Self::Noise => "Шум",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl SelectionRect {
    pub fn from_points(x0: u32, y0: u32, x1: u32, y1: u32) -> Self {
        let min_x = x0.min(x1).min(SKIN_SIZE - 1);
        let min_y = y0.min(y1).min(SKIN_SIZE - 1);
        let max_x = x0.max(x1).min(SKIN_SIZE - 1);
        let max_y = y0.max(y1).min(SKIN_SIZE - 1);
        Self {
            x: min_x,
            y: min_y,
            w: max_x - min_x + 1,
            h: max_y - min_y + 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ToolSettings {
    pub tool: PaintTool,
    pub brush_size: u32,
    pub brush_shape: BrushShape,
    pub opacity: u8,
    pub mirror_x: bool,
    pub lock_face: bool,
    pub overwrite_alpha: bool,
    pub bucket_mode: BucketMode,
    pub bucket_tolerance: u8,
    pub rect_filled: bool,
    pub shade_mode: ShadeMode,
    pub shade_strength: u8,
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            tool: PaintTool::Brush,
            brush_size: 1,
            brush_shape: BrushShape::Square,
            opacity: 255,
            mirror_x: false,
            lock_face: false,
            overwrite_alpha: false,
            bucket_mode: BucketMode::Connected,
            bucket_tolerance: 0,
            rect_filled: true,
            shade_mode: ShadeMode::Darken,
            shade_strength: 18,
        }
    }
}

pub struct ClipboardBuffer {
    pub w: u32,
    pub h: u32,
    pub pixels: Vec<[u8; 4]>,
}

pub struct SkinCanvas {
    pub pixels: Vec<[u8; 4]>,
    pub model_type: SkinModelType,
    pub version: u64,
    pub dirty: bool,
    pub selection: Option<SelectionRect>,
    pub clipboard: Option<ClipboardBuffer>,

    undo_stack: Vec<Vec<[u8; 4]>>,
    redo_stack: Vec<Vec<[u8; 4]>>,
    clean_undo_len: Option<usize>,
    stroke_snapshot: Option<Vec<[u8; 4]>>,
    stroke_visited: Vec<bool>,
    stroke_locked_layer: Option<SkinLayer>,
    noise_seed: u32,
}

impl SkinCanvas {
    pub fn new_mannequin(model_type: SkinModelType) -> Self {
        Self {
            pixels: generate_mannequin_skin(model_type),
            model_type,
            version: 1,
            dirty: false,
            selection: None,
            clipboard: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clean_undo_len: Some(0),
            stroke_snapshot: None,
            stroke_visited: vec![false; (SKIN_SIZE * SKIN_SIZE) as usize],
            stroke_locked_layer: None,
            noise_seed: 0x1234_5678,
        }
    }

    #[cfg(test)]
    pub fn new_blank(model_type: SkinModelType) -> Self {
        Self {
            pixels: vec![[0, 0, 0, 0]; (SKIN_SIZE * SKIN_SIZE) as usize],
            model_type,
            version: 1,
            dirty: false,
            selection: None,
            clipboard: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clean_undo_len: Some(0),
            stroke_snapshot: None,
            stroke_visited: vec![false; (SKIN_SIZE * SKIN_SIZE) as usize],
            stroke_locked_layer: None,
            noise_seed: 0x1234_5678,
        }
    }

    pub fn reset_to_mannequin(&mut self) {
        self.push_undo_snapshot();
        self.pixels = generate_mannequin_skin(self.model_type);
        self.selection = None;
        self.mark_clean();
        self.version = self.version.wrapping_add(1);
    }

    pub fn reset_to_blank(&mut self) {
        self.push_undo_snapshot();
        self.pixels = vec![[0, 0, 0, 0]; (SKIN_SIZE * SKIN_SIZE) as usize];
        self.selection = None;
        self.mark_clean();
        self.version = self.version.wrapping_add(1);
    }

    pub fn pixel(&self, u: u32, v: u32) -> [u8; 4] {
        if u >= SKIN_SIZE || v >= SKIN_SIZE {
            return [0, 0, 0, 0];
        }
        self.pixels[(v * SKIN_SIZE + u) as usize]
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.pixels.clone());
            self.pixels = prev;
            self.version = self.version.wrapping_add(1);
            self.refresh_dirty();
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.pixels.clone());
            self.pixels = next;
            self.version = self.version.wrapping_add(1);
            self.refresh_dirty();
            true
        } else {
            false
        }
    }

    pub fn begin_stroke(&mut self) {
        self.stroke_snapshot = Some(self.pixels.clone());
        self.stroke_visited.fill(false);
        self.stroke_locked_layer = None;
    }

    pub fn set_stroke_locked_layer(&mut self, layer: Option<SkinLayer>) {
        self.stroke_locked_layer = layer;
    }

    pub fn restore_stroke_preview(&mut self) {
        if let Some(ref snap) = self.stroke_snapshot {
            self.pixels.clone_from(snap);
            self.version = self.version.wrapping_add(1);
        }
    }

    pub fn end_stroke(&mut self) {
        if let Some(snap) = self.stroke_snapshot.take() {
            if snap != self.pixels {
                self.push_undo_state(snap);
                self.refresh_dirty();
            }
        }
        self.stroke_visited.fill(false);
        self.stroke_locked_layer = None;
    }

    pub fn push_undo_snapshot(&mut self) {
        let snap = self.pixels.clone();
        self.push_undo_state(snap);
    }

    fn push_undo_state(&mut self, state: Vec<[u8; 4]>) {
        if let Some(clean_len) = self.clean_undo_len {
            if self.undo_stack.len() < clean_len {
                self.clean_undo_len = None;
            }
        }
        if self.undo_stack.len() >= MAX_HISTORY {
            self.undo_stack.remove(0);
            if let Some(ref mut clean_len) = self.clean_undo_len {
                if *clean_len == 0 {
                    self.clean_undo_len = None;
                } else {
                    *clean_len -= 1;
                }
            }
        }
        self.undo_stack.push(state);
        self.redo_stack.clear();
    }

    fn mark_clean(&mut self) {
        self.clean_undo_len = Some(self.undo_stack.len());
        self.dirty = false;
    }

    fn refresh_dirty(&mut self) {
        self.dirty = self.clean_undo_len != Some(self.undo_stack.len());
    }

    fn bump_version(&mut self) {
        self.version = self.version.wrapping_add(1);
        self.refresh_dirty();
    }

    pub fn load_from_png(&mut self, path: &Path, lang: Language) -> Result<bool, String> {
        let img = image::open(path).map_err(|e| lang.failed_to_open_file(&e))?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();

        let new_pixels: Vec<[u8; 4]>;
        let mut upgraded = false;

        if w == 64 && h == 64 {
            new_pixels = rgba.pixels().map(|p| p.0).collect();
        } else if w == 64 && h == 32 {
            let raw: Vec<[u8; 4]> = rgba.pixels().map(|p| p.0).collect();
            new_pixels = convert_64x32_to_64x64(&raw);
            upgraded = true;
        } else {
            return Err(lang.unsupported_skin_size(w, h));
        }

        self.push_undo_snapshot();
        self.pixels = new_pixels;
        self.selection = None;
        self.version = self.version.wrapping_add(1);
        self.mark_clean();
        Ok(upgraded)
    }

    pub fn save_to_png(&mut self, path: &Path, lang: Language) -> Result<(), String> {
        let mut img = image::RgbaImage::new(SKIN_SIZE, SKIN_SIZE);
        for y in 0..SKIN_SIZE {
            for x in 0..SKIN_SIZE {
                let c = self.pixel(x, y);
                img.put_pixel(x, y, image::Rgba(c));
            }
        }
        img.save(path)
            .map_err(|e| lang.failed_to_save_png(&e))?;
        self.mark_clean();
        Ok(())
    }

    /// Рисует мазок кисти / ластика / тона с интерполяцией от prev до cur.
    pub fn apply_stroke_segment(
        &mut self,
        prev: Option<(u32, u32)>,
        cur: (u32, u32),
        color: [u8; 4],
        settings: &ToolSettings,
        locked_face: Option<FaceUvRect>,
    ) {
        let points = match prev {
            Some((x0, y0)) => bresenham_line(x0 as i32, y0 as i32, cur.0 as i32, cur.1 as i32),
            None => vec![(cur.0 as i32, cur.1 as i32)],
        };

        let mut changed = false;
        for (px, py) in points {
            if px < 0 || py < 0 || px >= SKIN_SIZE as i32 || py >= SKIN_SIZE as i32 {
                continue;
            }
            changed |= self.apply_brush_dab(
                px as u32,
                py as u32,
                color,
                settings,
                locked_face,
            );
        }

        if changed {
            self.version = self.version.wrapping_add(1);
        }
    }

    fn apply_brush_dab(
        &mut self,
        cx: u32,
        cy: u32,
        color: [u8; 4],
        settings: &ToolSettings,
        locked_face: Option<FaceUvRect>,
    ) -> bool {
        let size = settings.brush_size.clamp(1, 8) as i32;
        let offset_min = -(size - 1) / 2;
        let offset_max = size / 2;
        let radius_sq = ((size as f32) * 0.5).powi(2) + 0.15;

        let mut changed = false;
        for dy in offset_min..=offset_max {
            for dx in offset_min..=offset_max {
                if settings.brush_shape == BrushShape::Circle && size > 1 {
                    let fx = dx as f32 + if size % 2 == 0 { -0.5 } else { 0.0 };
                    let fy = dy as f32 + if size % 2 == 0 { -0.5 } else { 0.0 };
                    if fx * fx + fy * fy > radius_sq {
                        continue;
                    }
                }

                let px = cx as i32 + dx;
                let py = cy as i32 + dy;
                if px < 0 || py < 0 || px >= SKIN_SIZE as i32 || py >= SKIN_SIZE as i32 {
                    continue;
                }
                let u = px as u32;
                let v = py as u32;

                if settings.lock_face {
                    if let Some(face) = locked_face {
                        if !face.contains(u, v) {
                            continue;
                        }
                    }
                }

                changed |= self.apply_single_pixel(u, v, color, settings);
                if settings.mirror_x {
                    if let Some((mu, mv)) = mirror_pixel_x(u, v, self.model_type) {
                        if (mu, mv) != (u, v) {
                            changed |= self.apply_single_pixel(mu, mv, color, settings);
                        }
                    }
                }
            }
        }

        changed
    }

    fn apply_single_pixel(
        &mut self,
        u: u32,
        v: u32,
        color: [u8; 4],
        settings: &ToolSettings,
    ) -> bool {
        if let Some(sel) = self.selection {
            if u < sel.x || u >= sel.x + sel.w || v < sel.y || v >= sel.y + sel.h {
                return false;
            }
        }

        let idx = (v * SKIN_SIZE + u) as usize;
        if self.stroke_visited[idx] {
            return false;
        }

        let current = self.pixels[idx];
        let next = match settings.tool {
            PaintTool::Brush => {
                let mut src = color;
                src[3] = ((src[3] as u16 * settings.opacity as u16) / 255) as u8;
                if settings.overwrite_alpha {
                    self.stroke_visited[idx] = true;
                    src
                } else {
                    self.stroke_visited[idx] = true;
                    blend_rgba(current, src)
                }
            }
            PaintTool::Eraser => {
                if let Some(locked_layer) = self.stroke_locked_layer {
                    if find_face_at_uv(u, v, self.model_type)
                        .is_some_and(|face| face.box_id.layer() != locked_layer)
                    {
                        return false;
                    }
                }
                self.stroke_visited[idx] = true;
                if settings.opacity >= 255 || settings.overwrite_alpha {
                    [0, 0, 0, 0]
                } else {
                    let keep = 255 - settings.opacity;
                    let new_a = ((current[3] as u16 * keep as u16) / 255) as u8;
                    if new_a == 0 {
                        [0, 0, 0, 0]
                    } else {
                        [current[0], current[1], current[2], new_a]
                    }
                }
            }
            PaintTool::Shade => {
                self.stroke_visited[idx] = true;
                if current[3] == 0 {
                    current
                } else {
                    self.shade_pixel(current, settings.shade_mode, settings.shade_strength)
                }
            }
            _ => return false,
        };

        if next != current {
            self.pixels[idx] = next;
            true
        } else {
            false
        }
    }

    fn shade_pixel(&mut self, c: [u8; 4], mode: ShadeMode, strength: u8) -> [u8; 4] {
        let delta = match mode {
            ShadeMode::Lighten => strength as i16,
            ShadeMode::Darken => -(strength as i16),
            ShadeMode::Noise => {
                self.noise_seed = self
                    .noise_seed
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                let signed = ((self.noise_seed >> 24) as i16) - 128;
                (signed * strength as i16) / 128
            }
        };

        let adjust = |channel: u8| -> u8 { (channel as i16 + delta).clamp(0, 255) as u8 };
        [adjust(c[0]), adjust(c[1]), adjust(c[2]), c[3]]
    }

    /// Предпросмотр линии от start до end (вызывается после restore_stroke_preview).
    pub fn preview_line(
        &mut self,
        start: (u32, u32),
        end: (u32, u32),
        color: [u8; 4],
        settings: &ToolSettings,
        locked_face: Option<FaceUvRect>,
    ) {
        self.restore_stroke_preview();
        self.stroke_visited.fill(false);

        let line_settings = ToolSettings {
            tool: PaintTool::Brush,
            ..settings.clone()
        };
        let pts = bresenham_line(start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);
        for (px, py) in pts {
            if px >= 0 && py >= 0 && px < SKIN_SIZE as i32 && py < SKIN_SIZE as i32 {
                self.apply_brush_dab(
                    px as u32,
                    py as u32,
                    color,
                    &line_settings,
                    locked_face,
                );
            }
        }
        self.version = self.version.wrapping_add(1);
    }

    /// Предпросмотр прямоугольника от start до end.
    pub fn preview_rect(
        &mut self,
        start: (u32, u32),
        end: (u32, u32),
        color: [u8; 4],
        settings: &ToolSettings,
        locked_face: Option<FaceUvRect>,
    ) {
        self.restore_stroke_preview();
        self.stroke_visited.fill(false);

        let rect_settings = ToolSettings {
            tool: PaintTool::Brush,
            brush_size: 1,
            ..settings.clone()
        };

        let x0 = start.0.min(end.0);
        let x1 = start.0.max(end.0);
        let y0 = start.1.min(end.1);
        let y1 = start.1.max(end.1);

        for y in y0..=y1 {
            for x in x0..=x1 {
                let is_border = x == x0 || x == x1 || y == y0 || y == y1;
                if !settings.rect_filled && !is_border {
                    continue;
                }
                if settings.lock_face {
                    if let Some(face) = locked_face {
                        if !face.contains(x, y) {
                            continue;
                        }
                    }
                }
                self.apply_single_pixel(x, y, color, &rect_settings);
                if settings.mirror_x {
                    if let Some((mu, mv)) = mirror_pixel_x(x, y, self.model_type) {
                        if (mu, mv) != (x, y) {
                            self.apply_single_pixel(mu, mv, color, &rect_settings);
                        }
                    }
                }
            }
        }
        self.version = self.version.wrapping_add(1);
    }

    /// Выполняет заливку (Paint Bucket) в указанном режиме.
    pub fn apply_bucket(
        &mut self,
        start_u: u32,
        start_v: u32,
        color: [u8; 4],
        settings: &ToolSettings,
    ) {
        if start_u >= SKIN_SIZE || start_v >= SKIN_SIZE {
            return;
        }

        let mut fill_color = color;
        fill_color[3] = ((fill_color[3] as u16 * settings.opacity as u16) / 255) as u8;

        self.push_undo_snapshot();
        let mut changed = false;

        match settings.bucket_mode {
            BucketMode::Face => {
                if let Some(face) = find_face_at_uv(start_u, start_v, self.model_type) {
                    changed = self.fill_rect_uv(face, fill_color, settings);
                    if settings.mirror_x {
                        if let Some((mu, mv)) = mirror_pixel_x(start_u, start_v, self.model_type) {
                            if let Some(mface) = find_face_at_uv(mu, mv, self.model_type) {
                                changed |= self.fill_rect_uv(mface, fill_color, settings);
                            }
                        }
                    }
                }
            }
            BucketMode::Element => {
                if let Some(face) = find_face_at_uv(start_u, start_v, self.model_type) {
                    for f in box_uv_bounds(face.box_id, self.model_type) {
                        changed |= self.fill_rect_uv(f, fill_color, settings);
                    }
                    if settings.mirror_x {
                        let partner = face.box_id.mirror_partner();
                        if partner != face.box_id {
                            for f in box_uv_bounds(partner, self.model_type) {
                                changed |= self.fill_rect_uv(f, fill_color, settings);
                            }
                        }
                    }
                }
            }
            BucketMode::GlobalColor => {
                let target = self.pixel(start_u, start_v);
                for y in 0..SKIN_SIZE {
                    for x in 0..SKIN_SIZE {
                        if color_within_tolerance(self.pixel(x, y), target, settings.bucket_tolerance)
                        {
                            changed |= self.write_bucket_pixel(x, y, fill_color, settings);
                        }
                    }
                }
            }
            BucketMode::Connected => {
                let bounds = if settings.lock_face {
                    find_face_at_uv(start_u, start_v, self.model_type)
                } else {
                    None
                };
                changed = self.flood_fill_at(start_u, start_v, fill_color, settings, bounds);
                if settings.mirror_x {
                    if let Some((mu, mv)) = mirror_pixel_x(start_u, start_v, self.model_type) {
                        let mbounds = if settings.lock_face {
                            find_face_at_uv(mu, mv, self.model_type)
                        } else {
                            None
                        };
                        changed |= self.flood_fill_at(mu, mv, fill_color, settings, mbounds);
                    }
                }
            }
        }

        if changed {
            self.bump_version();
        } else {
            self.undo_stack.pop();
        }
    }

    fn write_bucket_pixel(
        &mut self,
        u: u32,
        v: u32,
        fill_color: [u8; 4],
        settings: &ToolSettings,
    ) -> bool {
        if let Some(sel) = self.selection {
            if u < sel.x || u >= sel.x + sel.w || v < sel.y || v >= sel.y + sel.h {
                return false;
            }
        }
        let idx = (v * SKIN_SIZE + u) as usize;
        let current = self.pixels[idx];
        let next = if settings.overwrite_alpha {
            fill_color
        } else {
            blend_rgba(current, fill_color)
        };
        if next != current {
            self.pixels[idx] = next;
            true
        } else {
            false
        }
    }

    fn fill_rect_uv(
        &mut self,
        rect: FaceUvRect,
        fill_color: [u8; 4],
        settings: &ToolSettings,
    ) -> bool {
        let mut changed = false;
        for v in rect.v..(rect.v + rect.h) {
            for u in rect.u..(rect.u + rect.w) {
                changed |= self.write_bucket_pixel(u, v, fill_color, settings);
            }
        }
        changed
    }

    fn flood_fill_at(
        &mut self,
        start_u: u32,
        start_v: u32,
        fill_color: [u8; 4],
        settings: &ToolSettings,
        bounds: Option<FaceUvRect>,
    ) -> bool {
        let target = self.pixel(start_u, start_v);
        let mut visited = vec![false; (SKIN_SIZE * SKIN_SIZE) as usize];
        let mut queue = VecDeque::new();
        queue.push_back((start_u, start_v));
        visited[(start_v * SKIN_SIZE + start_u) as usize] = true;

        let mut changed = false;
        while let Some((u, v)) = queue.pop_front() {
            if let Some(face) = bounds {
                if !face.contains(u, v) {
                    continue;
                }
            }
            if !color_within_tolerance(self.pixel(u, v), target, settings.bucket_tolerance) {
                continue;
            }
            changed |= self.write_bucket_pixel(u, v, fill_color, settings);

            let neighbors = [
                (u.wrapping_sub(1), v, u > 0),
                (u + 1, v, u + 1 < SKIN_SIZE),
                (u, v.wrapping_sub(1), v > 0),
                (u, v + 1, v + 1 < SKIN_SIZE),
            ];
            for (nu, nv, valid) in neighbors {
                if !valid {
                    continue;
                }
                let nidx = (nv * SKIN_SIZE + nu) as usize;
                if !visited[nidx] {
                    visited[nidx] = true;
                    queue.push_back((nu, nv));
                }
            }
        }
        changed
    }

    pub fn copy_selection(&mut self) -> bool {
        let Some(sel) = self.selection else {
            return false;
        };
        let mut buf = Vec::with_capacity((sel.w * sel.h) as usize);
        for dy in 0..sel.h {
            for dx in 0..sel.w {
                buf.push(self.pixel(sel.x + dx, sel.y + dy));
            }
        }
        self.clipboard = Some(ClipboardBuffer {
            w: sel.w,
            h: sel.h,
            pixels: buf,
        });
        true
    }

    pub fn paste_selection(&mut self) -> bool {
        let Some(ref clip) = self.clipboard else {
            return false;
        };
        let target_x = self.selection.map_or(0, |s| s.x);
        let target_y = self.selection.map_or(0, |s| s.y);
        let clip_w = clip.w;
        let clip_h = clip.h;
        let clip_pixels = clip.pixels.clone();

        self.push_undo_snapshot();
        let mut changed = false;
        for dy in 0..clip_h {
            for dx in 0..clip_w {
                let u = target_x + dx;
                let v = target_y + dy;
                if u >= SKIN_SIZE || v >= SKIN_SIZE {
                    continue;
                }
                let src = clip_pixels[(dy * clip_w + dx) as usize];
                if src[3] == 0 {
                    continue;
                }
                let idx = (v * SKIN_SIZE + u) as usize;
                let next = blend_rgba(self.pixels[idx], src);
                if next != self.pixels[idx] {
                    self.pixels[idx] = next;
                    changed = true;
                }
            }
        }
        if changed {
            self.selection = Some(SelectionRect {
                x: target_x,
                y: target_y,
                w: clip_w.min(SKIN_SIZE - target_x),
                h: clip_h.min(SKIN_SIZE - target_y),
            });
            self.bump_version();
        } else {
            self.undo_stack.pop();
        }
        changed
    }

    pub fn clear_selection(&mut self) -> bool {
        let Some(sel) = self.selection else {
            return false;
        };
        self.push_undo_snapshot();
        let mut changed = false;
        for dy in 0..sel.h {
            for dx in 0..sel.w {
                let idx = ((sel.y + dy) * SKIN_SIZE + (sel.x + dx)) as usize;
                if self.pixels[idx] != [0, 0, 0, 0] {
                    self.pixels[idx] = [0, 0, 0, 0];
                    changed = true;
                }
            }
        }
        if changed {
            self.bump_version();
        } else {
            self.undo_stack.pop();
        }
        changed
    }

    pub fn flip_selection_horizontal(&mut self) -> bool {
        let Some(sel) = self.selection else {
            return false;
        };
        self.push_undo_snapshot();
        let mut changed = false;
        for dy in 0..sel.h {
            for dx in 0..(sel.w / 2) {
                let left_idx = ((sel.y + dy) * SKIN_SIZE + (sel.x + dx)) as usize;
                let right_idx = ((sel.y + dy) * SKIN_SIZE + (sel.x + sel.w - 1 - dx)) as usize;
                if self.pixels[left_idx] != self.pixels[right_idx] {
                    self.pixels.swap(left_idx, right_idx);
                    changed = true;
                }
            }
        }
        if changed {
            self.bump_version();
        } else {
            self.undo_stack.pop();
        }
        changed
    }

    pub fn flip_selection_vertical(&mut self) -> bool {
        let Some(sel) = self.selection else {
            return false;
        };
        self.push_undo_snapshot();
        let mut changed = false;
        for dy in 0..(sel.h / 2) {
            for dx in 0..sel.w {
                let top_idx = ((sel.y + dy) * SKIN_SIZE + (sel.x + dx)) as usize;
                let bot_idx = ((sel.y + sel.h - 1 - dy) * SKIN_SIZE + (sel.x + dx)) as usize;
                if self.pixels[top_idx] != self.pixels[bot_idx] {
                    self.pixels.swap(top_idx, bot_idx);
                    changed = true;
                }
            }
        }
        if changed {
            self.bump_version();
        } else {
            self.undo_stack.pop();
        }
        changed
    }
}

fn blend_rgba(dst: [u8; 4], src: [u8; 4]) -> [u8; 4] {
    if src[3] == 255 || dst[3] == 0 {
        return src;
    }
    if src[3] == 0 {
        return dst;
    }

    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0001 {
        return [0, 0, 0, 0];
    }

    let blend_c = |sc: u8, dc: u8| -> u8 {
        let num = sc as f32 * sa + dc as f32 * da * (1.0 - sa);
        (num / out_a).round().clamp(0.0, 255.0) as u8
    };

    [
        blend_c(src[0], dst[0]),
        blend_c(src[1], dst[1]),
        blend_c(src[2], dst[2]),
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

fn color_within_tolerance(a: [u8; 4], b: [u8; 4], tolerance: u8) -> bool {
    let diff_r = a[0].abs_diff(b[0]);
    let diff_g = a[1].abs_diff(b[1]);
    let diff_b = a[2].abs_diff(b[2]);
    let diff_a = a[3].abs_diff(b[3]);
    diff_r.max(diff_g).max(diff_b).max(diff_a) <= tolerance
}

fn bresenham_line(mut x0: i32, mut y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points = Vec::new();
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        points.push((x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }

    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brush_stroke_and_undo_redo() {
        let mut canvas = SkinCanvas::new_blank(SkinModelType::Classic);
        let settings = ToolSettings::default();
        let red = [220, 40, 40, 255];

        canvas.begin_stroke();
        canvas.apply_stroke_segment(None, (10, 10), red, &settings, None);
        canvas.end_stroke();

        assert_eq!(canvas.pixel(10, 10), red);
        assert!(canvas.can_undo());

        assert!(canvas.undo());
        assert_eq!(canvas.pixel(10, 10), [0, 0, 0, 0]);
        assert!(canvas.can_redo());

        assert!(canvas.redo());
        assert_eq!(canvas.pixel(10, 10), red);
    }

    #[test]
    fn bucket_face_fills_only_target_face() {
        let mut canvas = SkinCanvas::new_blank(SkinModelType::Classic);
        let mut settings = ToolSettings::default();
        settings.tool = PaintTool::Bucket;
        settings.bucket_mode = BucketMode::Face;
        let blue = [59, 130, 246, 255];

        // Перед головы: (8..16, 8..16)
        canvas.apply_bucket(9, 9, blue, &settings);
        assert_eq!(canvas.pixel(8, 8), blue);
        assert_eq!(canvas.pixel(15, 15), blue);
        assert_eq!(canvas.pixel(16, 8), [0, 0, 0, 0]);
    }

    #[test]
    fn dirty_tracks_edits_and_undo_to_clean_state() {
        let mut canvas = SkinCanvas::new_blank(SkinModelType::Classic);
        let settings = ToolSettings::default();
        assert!(!settings.lock_face);
        assert!(!canvas.dirty);

        canvas.begin_stroke();
        canvas.apply_stroke_segment(None, (10, 10), [255, 0, 0, 255], &settings, None);
        canvas.end_stroke();
        assert!(canvas.dirty);

        assert!(canvas.undo());
        assert!(!canvas.dirty);

        assert!(canvas.redo());
        assert!(canvas.dirty);
    }

    #[test]
    fn eraser_locked_to_overlay_does_not_erase_base_layer() {
        let mut canvas = SkinCanvas::new_blank(SkinModelType::Classic);
        let mut settings = ToolSettings::default();
        settings.tool = PaintTool::Eraser;
        let opaque = [200, 120, 80, 255];

        // Базовый слой Head (8, 8) и второй слой Hat (40, 8)
        canvas.pixels[(8 * SKIN_SIZE + 8) as usize] = opaque;
        canvas.pixels[(8 * SKIN_SIZE + 40) as usize] = opaque;

        canvas.begin_stroke();
        canvas.set_stroke_locked_layer(Some(SkinLayer::Overlay));
        canvas.apply_stroke_segment(None, (40, 8), [0, 0, 0, 0], &settings, None);
        canvas.apply_stroke_segment(Some((40, 8)), (8, 8), [0, 0, 0, 0], &settings, None);
        canvas.end_stroke();

        assert_eq!(canvas.pixel(40, 8), [0, 0, 0, 0]);
        assert_eq!(canvas.pixel(8, 8), opaque);
    }
}
