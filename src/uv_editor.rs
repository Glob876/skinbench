use egui::{
    Align2, Color32, ColorImage, FontId, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions,
    Ui, Vec2,
};

use crate::canvas::{PaintTool, SKIN_SIZE, SelectionRect, SkinCanvas, ToolSettings};
use crate::color_picker::ColorState;
use crate::i18n::Language;
use crate::icons::{IconId, icon_button};
use crate::settings::{HotkeyAction, HotkeyMap};
use crate::skin_model::{FaceUvRect, SkinLayer, find_face_at_uv, uv_region_summaries};
use crate::theme::ThemeColors;

pub struct UvEditorState {
    pub zoom: f32,
    pub pan: Vec2,
    pub show_regions: bool,
    pub show_pixel_grid: bool,

    texture: Option<TextureHandle>,
    uploaded_version: u64,

    active_stroke: bool,
    stroke_start_uv: Option<(u32, u32)>,
    stroke_prev_uv: Option<(u32, u32)>,
    stroke_locked_face: Option<FaceUvRect>,
    fit_on_next_frame: bool,
}

impl Default for UvEditorState {
    fn default() -> Self {
        Self {
            zoom: 4.0,
            pan: Vec2::ZERO,
            show_regions: true,
            show_pixel_grid: true,
            texture: None,
            uploaded_version: 0,
            active_stroke: false,
            stroke_start_uv: None,
            stroke_prev_uv: None,
            stroke_locked_face: None,
            fit_on_next_frame: true,
        }
    }
}

/// Shared editor state passed into the 2D UV view for one frame.
pub struct UvEditorFrame<'a> {
    pub theme: &'a ThemeColors,
    pub lang: Language,
    pub hotkeys: &'a HotkeyMap,
    pub canvas: &'a mut SkinCanvas,
    pub settings: &'a ToolSettings,
    pub colors: &'a mut ColorState,
    pub hover_uv: &'a mut Option<(u32, u32)>,
    pub visibility: &'a [bool; 12],
}

impl UvEditorState {
    pub fn fit_to_view(&mut self) {
        self.fit_on_next_frame = true;
    }

    pub fn ui(&mut self, ui: &mut Ui, frame: UvEditorFrame<'_>) {
        let UvEditorFrame {
            theme,
            lang,
            hotkeys,
            canvas,
            settings,
            colors,
            hover_uv,
            visibility,
        } = frame;
        self.sync_texture(ui.ctx(), canvas);
        let s = lang.strings();

        // Мини-тулбар 2D UV-редактора
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if icon_button(
                ui,
                theme,
                IconId::Grid,
                22.0,
                13.0,
                self.show_pixel_grid,
                true,
            )
            .on_hover_text(s.uv_pixel_grid)
            .clicked()
            {
                self.show_pixel_grid = !self.show_pixel_grid;
            }
            if icon_button(
                ui,
                theme,
                IconId::Layers,
                22.0,
                13.0,
                self.show_regions,
                true,
            )
            .on_hover_text(s.uv_highlight_parts)
            .clicked()
            {
                self.show_regions = !self.show_regions;
            }
            if icon_button(ui, theme, IconId::ResetCamera, 22.0, 13.0, false, true)
                .on_hover_text(s.uv_fit_texture)
                .clicked()
            {
                self.fit_on_next_frame = true;
            }

            ui.separator();

            let has_sel = canvas.selection.is_some();
            let copy_tip = format!(
                "{} ({})",
                s.uv_copy_selection,
                hotkeys.get(HotkeyAction::Copy).format()
            );
            if icon_button(ui, theme, IconId::Copy, 22.0, 13.0, false, has_sel)
                .on_hover_text(&copy_tip)
                .clicked()
            {
                canvas.copy_selection();
            }
            let paste_tip = format!(
                "{} ({})",
                s.uv_paste,
                hotkeys.get(HotkeyAction::Paste).format()
            );
            if icon_button(
                ui,
                theme,
                IconId::Paste,
                22.0,
                13.0,
                false,
                canvas.clipboard.is_some(),
            )
            .on_hover_text(&paste_tip)
            .clicked()
            {
                canvas.paste_selection();
            }
            if icon_button(ui, theme, IconId::MirrorX, 22.0, 13.0, false, has_sel)
                .on_hover_text(s.uv_flip_h)
                .clicked()
            {
                canvas.flip_selection_horizontal();
            }
            if icon_button(ui, theme, IconId::FlipY, 22.0, 13.0, false, has_sel)
                .on_hover_text(s.uv_flip_v)
                .clicked()
            {
                canvas.flip_selection_vertical();
            }
            let del_tip = format!(
                "{} ({})",
                s.uv_clear_selection,
                hotkeys.get(HotkeyAction::DeleteSelection).format()
            );
            if icon_button(ui, theme, IconId::Trash, 22.0, 13.0, false, has_sel)
                .on_hover_text(&del_tip)
                .clicked()
            {
                canvas.clear_selection();
            }
        });

        ui.add_space(3.0);

        let available = ui.available_size();
        let canvas_size = Vec2::new(available.x.max(64.0), available.y.max(64.0));
        let (rect, response) = ui.allocate_exact_size(canvas_size, Sense::click_and_drag());

        if self.fit_on_next_frame {
            let min_dim = (rect.width().min(rect.height()) - 12.0).max(64.0);
            self.zoom = (min_dim / SKIN_SIZE as f32).clamp(1.0, 24.0);
            self.pan = Vec2::ZERO;
            self.fit_on_next_frame = false;
        }

        // Зум колёсиком к курсору и панорамирование ПКМ / СКМ
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                let factor = (1.0 + scroll * 0.0025).clamp(0.75, 1.35);
                let old_zoom = self.zoom;
                let new_zoom = (old_zoom * factor).clamp(1.5, 28.0);
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let center = rect.center() + self.pan;
                    let rel = pointer - center;
                    self.pan -= rel * (new_zoom / old_zoom - 1.0);
                }
                self.zoom = new_zoom;
            }
        }

        if response.dragged_by(egui::PointerButton::Secondary)
            || response.dragged_by(egui::PointerButton::Middle)
        {
            self.pan += response.drag_delta();
        }

        let tex_side = SKIN_SIZE as f32 * self.zoom;
        let tex_center = rect.center() + self.pan;
        let tex_rect = Rect::from_center_size(tex_center, Vec2::splat(tex_side));

        // Фон вьюпорта (OLED #000000)
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, theme.bg_viewport);

        // Тёмная шахматная подложка под 64x64
        draw_checkerboard(&painter, tex_rect, self.zoom);

        if let Some(ref tex) = self.texture {
            painter.image(
                tex.id(),
                tex_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Сетка пикселей
        if self.show_pixel_grid && self.zoom >= 3.5 {
            let grid_alpha = ((self.zoom - 3.0) * 12.0).clamp(22.0, 56.0) as u8;
            let hairline_width = (0.45_f32).min(1.0 / ui.ctx().pixels_per_point());
            let grid_stroke = Stroke::new(
                hairline_width,
                Color32::from_rgba_unmultiplied(175, 205, 185, grid_alpha),
            );
            for i in 1..SKIN_SIZE {
                let offset = i as f32 * self.zoom;
                let x = tex_rect.min.x + offset;
                let y = tex_rect.min.y + offset;
                painter.line_segment(
                    [Pos2::new(x, tex_rect.min.y), Pos2::new(x, tex_rect.max.y)],
                    grid_stroke,
                );
                painter.line_segment(
                    [Pos2::new(tex_rect.min.x, y), Pos2::new(tex_rect.max.x, y)],
                    grid_stroke,
                );
            }
        }

        // Подсветка областей частей тела
        if self.show_regions {
            for region in uv_region_summaries(canvas.model_type) {
                let r_min = Pos2::new(
                    tex_rect.min.x + region.u as f32 * self.zoom,
                    tex_rect.min.y + region.v as f32 * self.zoom,
                );
                let r_max = Pos2::new(
                    r_min.x + region.w as f32 * self.zoom,
                    r_min.y + region.h as f32 * self.zoom,
                );
                let reg_rect = Rect::from_min_max(r_min, r_max);
                let box_idx = region.box_id.index();
                let is_vis = visibility[box_idx];
                let border_col = if region.box_id.layer() == SkinLayer::Overlay {
                    if is_vis {
                        Color32::from_rgba_unmultiplied(
                            theme.overlay_label.r(),
                            theme.overlay_label.g(),
                            theme.overlay_label.b(),
                            120,
                        )
                    } else {
                        Color32::from_rgba_unmultiplied(
                            theme.text_disabled.r(),
                            theme.text_disabled.g(),
                            theme.text_disabled.b(),
                            55,
                        )
                    }
                } else if is_vis {
                    Color32::from_rgba_unmultiplied(
                        theme.text_muted.r(),
                        theme.text_muted.g(),
                        theme.text_muted.b(),
                        110,
                    )
                } else {
                    Color32::from_rgba_unmultiplied(
                        theme.text_disabled.r(),
                        theme.text_disabled.g(),
                        theme.text_disabled.b(),
                        45,
                    )
                };
                painter.rect_stroke(
                    reg_rect,
                    0.0,
                    Stroke::new(1.0, border_col),
                    egui::StrokeKind::Inside,
                );

                if self.zoom >= 4.0 {
                    painter.text(
                        Pos2::new(reg_rect.min.x + 2.0, reg_rect.min.y + 1.0),
                        Align2::LEFT_TOP,
                        region.box_id.short_label(lang),
                        FontId::proportional(9.5),
                        border_col,
                    );
                }
            }
        }

        // Рамка выделения
        if let Some(sel) = canvas.selection {
            let s_min = Pos2::new(
                tex_rect.min.x + sel.x as f32 * self.zoom,
                tex_rect.min.y + sel.y as f32 * self.zoom,
            );
            let s_max = Pos2::new(
                s_min.x + sel.w as f32 * self.zoom,
                s_min.y + sel.h as f32 * self.zoom,
            );
            let sel_rect = Rect::from_min_max(s_min, s_max);
            painter.rect_filled(
                sel_rect,
                0.0,
                Color32::from_rgba_unmultiplied(
                    theme.accent.r(),
                    theme.accent.g(),
                    theme.accent.b(),
                    36,
                ),
            );
            painter.rect_stroke(
                sel_rect,
                0.0,
                Stroke::new(1.5, theme.accent),
                egui::StrokeKind::Outside,
            );
        }

        // Внешняя рамка холста 64x64
        painter.rect_stroke(
            tex_rect,
            0.0,
            Stroke::new(1.0, theme.border),
            egui::StrokeKind::Outside,
        );
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, theme.border),
            egui::StrokeKind::Inside,
        );

        // Определяем UV под курсором
        let pointer_uv = response.hover_pos().and_then(|pos| {
            if !tex_rect.contains(pos) {
                return None;
            }
            let u = ((pos.x - tex_rect.min.x) / self.zoom).floor() as i32;
            let v = ((pos.y - tex_rect.min.y) / self.zoom).floor() as i32;
            if (0..SKIN_SIZE as i32).contains(&u) && (0..SKIN_SIZE as i32).contains(&v) {
                Some((u as u32, v as u32))
            } else {
                None
            }
        });

        if let Some(uv) = pointer_uv {
            *hover_uv = Some(uv);
        }

        // Подсветка текущего пикселя
        if let Some((hx, hy)) = *hover_uv {
            let p_min = Pos2::new(
                tex_rect.min.x + hx as f32 * self.zoom,
                tex_rect.min.y + hy as f32 * self.zoom,
            );
            let p_rect = Rect::from_min_size(p_min, Vec2::splat(self.zoom));
            painter.rect_stroke(
                p_rect,
                0.0,
                Stroke::new(1.2, theme.accent),
                egui::StrokeKind::Inside,
            );
        }

        // Обработка рисования ЛКМ на 2D-холсте
        self.handle_pointer_paint(ui, &response, pointer_uv, canvas, settings, colors);

        // Если после рисования изменилась текстура, обновим её сразу
        self.sync_texture(ui.ctx(), canvas);

        if response.hovered() {
            ui.painter().text(
                Pos2::new(rect.max.x - 6.0, rect.max.y - 4.0),
                Align2::RIGHT_BOTTOM,
                format!("{:.0}%", self.zoom * 25.0),
                FontId::monospace(10.0),
                theme.text_muted,
            );
        }
    }

    fn handle_pointer_paint(
        &mut self,
        ui: &Ui,
        response: &egui::Response,
        pointer_uv: Option<(u32, u32)>,
        canvas: &mut SkinCanvas,
        settings: &ToolSettings,
        colors: &mut ColorState,
    ) {
        let alt_held = ui.input(|i| i.modifiers.alt);
        if (alt_held || settings.tool == PaintTool::Eyedropper) && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        let primary_down =
            response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let primary_pressed = response.hovered() && ui.input(|i| i.pointer.primary_pressed());

        if alt_held || settings.tool == PaintTool::Eyedropper {
            if self.active_stroke {
                if settings.tool != PaintTool::Selection {
                    canvas.end_stroke();
                }
                self.active_stroke = false;
                self.stroke_start_uv = None;
                self.stroke_prev_uv = None;
                self.stroke_locked_face = None;
            }
            if (primary_pressed || primary_down)
                && let Some((u, v)) = pointer_uv
            {
                let c = canvas.pixel(u, v);
                if c[3] > 0 {
                    colors.set_primary_rgba(c);
                }
            }
            return;
        }

        if primary_pressed {
            if let Some((u, v)) = pointer_uv {
                match settings.tool {
                    PaintTool::Bucket => {
                        canvas.apply_bucket(u, v, colors.primary, settings);
                        colors.record_used_color(colors.primary);
                    }
                    PaintTool::Selection => {
                        self.active_stroke = true;
                        self.stroke_start_uv = Some((u, v));
                        canvas.selection = Some(SelectionRect::from_points(u, v, u, v));
                    }
                    PaintTool::Brush
                    | PaintTool::Eraser
                    | PaintTool::Shade
                    | PaintTool::Line
                    | PaintTool::Rectangle => {
                        self.active_stroke = true;
                        self.stroke_start_uv = Some((u, v));
                        self.stroke_prev_uv = Some((u, v));
                        self.stroke_locked_face = find_face_at_uv(u, v, canvas.model_type);
                        canvas.begin_stroke();
                        if settings.tool == PaintTool::Eraser
                            && canvas.pixel(u, v)[3] > 0
                            && self
                                .stroke_locked_face
                                .is_some_and(|face| face.box_id.layer() == SkinLayer::Overlay)
                        {
                            canvas.set_stroke_locked_layer(Some(SkinLayer::Overlay));
                        }

                        match settings.tool {
                            PaintTool::Line => {
                                canvas.preview_line(
                                    (u, v),
                                    (u, v),
                                    colors.primary,
                                    settings,
                                    self.stroke_locked_face,
                                );
                            }
                            PaintTool::Rectangle => {
                                canvas.preview_rect(
                                    (u, v),
                                    (u, v),
                                    colors.primary,
                                    settings,
                                    self.stroke_locked_face,
                                );
                            }
                            _ => {
                                canvas.apply_stroke_segment(
                                    None,
                                    (u, v),
                                    colors.primary,
                                    settings,
                                    self.stroke_locked_face,
                                );
                            }
                        }
                        if settings.tool != PaintTool::Eraser && settings.tool != PaintTool::Shade {
                            colors.record_used_color(colors.primary);
                        }
                    }
                    PaintTool::Eyedropper => {}
                }
            } else if settings.tool == PaintTool::Selection {
                canvas.selection = None;
            }
        } else if self.active_stroke && primary_down {
            if let Some((u, v)) = pointer_uv {
                match settings.tool {
                    PaintTool::Selection => {
                        if let Some(start) = self.stroke_start_uv {
                            canvas.selection =
                                Some(SelectionRect::from_points(start.0, start.1, u, v));
                        }
                    }
                    PaintTool::Line => {
                        if let Some(start) = self.stroke_start_uv {
                            canvas.preview_line(
                                start,
                                (u, v),
                                colors.primary,
                                settings,
                                self.stroke_locked_face,
                            );
                        }
                    }
                    PaintTool::Rectangle => {
                        if let Some(start) = self.stroke_start_uv {
                            canvas.preview_rect(
                                start,
                                (u, v),
                                colors.primary,
                                settings,
                                self.stroke_locked_face,
                            );
                        }
                    }
                    PaintTool::Brush | PaintTool::Eraser | PaintTool::Shade => {
                        canvas.apply_stroke_segment(
                            self.stroke_prev_uv,
                            (u, v),
                            colors.primary,
                            settings,
                            self.stroke_locked_face,
                        );
                        self.stroke_prev_uv = Some((u, v));
                    }
                    _ => {}
                }
            } else {
                self.stroke_prev_uv = None;
            }
        } else if self.active_stroke && !primary_down {
            if settings.tool != PaintTool::Selection {
                canvas.end_stroke();
            }
            self.active_stroke = false;
            self.stroke_start_uv = None;
            self.stroke_prev_uv = None;
            self.stroke_locked_face = None;
        }
    }

    fn sync_texture(&mut self, ctx: &egui::Context, canvas: &SkinCanvas) {
        if self.texture.is_some() && self.uploaded_version == canvas.version {
            return;
        }
        let mut pixels = Vec::with_capacity((SKIN_SIZE * SKIN_SIZE) as usize);
        for c in &canvas.pixels {
            pixels.push(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
        }
        let img = ColorImage::new([SKIN_SIZE as usize, SKIN_SIZE as usize], pixels);
        match self.texture {
            Some(ref mut tex) => tex.set(img, TextureOptions::NEAREST),
            None => {
                self.texture = Some(ctx.load_texture("skin_uv_2d", img, TextureOptions::NEAREST));
            }
        }
        self.uploaded_version = canvas.version;
    }
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect, zoom: f32) {
    let dark = Color32::from_rgb(9, 13, 10);
    let light = Color32::from_rgb(16, 22, 18);
    painter.rect_filled(rect, 0.0, dark);

    let cell = (zoom * 2.0).max(6.0);
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;

    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                continue;
            }
            let x0 = rect.min.x + c as f32 * cell;
            let y0 = rect.min.y + r as f32 * cell;
            let x1 = (x0 + cell).min(rect.max.x);
            let y1 = (y0 + cell).min(rect.max.y);
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1)),
                0.0,
                light,
            );
        }
    }
}
