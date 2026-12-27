use egui::{Color32, ColorImage, Pos2, Rect, Sense, TextureHandle, TextureOptions, Ui, Vec2};

use crate::i18n::Language;
use crate::icons::{IconId, icon_button};
use crate::m3::m3_slider_f32;
use crate::theme::ThemeColors;

pub struct ColorState {
    pub primary: [u8; 4],
    pub secondary: [u8; 4],
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
    pub alpha: u8,
    pub hex_input: String,
    pub recent: Vec<[u8; 4]>,
    pub palette: Vec<[u8; 4]>,
    sv_tex: Option<TextureHandle>,
    sv_cached_hue: f32,
    hue_tex: Option<TextureHandle>,
}

impl Default for ColorState {
    fn default() -> Self {
        let initial = [28, 178, 92, 255];
        let (h, s, v) = rgb_to_hsv(initial[0], initial[1], initial[2]);
        Self {
            primary: initial,
            secondary: [233, 240, 235, 255],
            hue: h,
            sat: s,
            val: v,
            alpha: 255,
            hex_input: format_hex(initial),
            recent: vec![
                [216, 178, 152, 255],
                [58, 44, 36, 255],
                [64, 114, 156, 255],
                [52, 58, 74, 255],
                [240, 240, 245, 255],
                [24, 24, 30, 255],
            ],
            palette: vec![
                [18, 18, 22, 255],
                [48, 48, 56, 255],
                [112, 116, 128, 255],
                [235, 235, 240, 255],
                [216, 178, 152, 255],
                [178, 134, 108, 255],
                [120, 78, 56, 255],
                [58, 44, 36, 255],
                [214, 68, 68, 255],
                [226, 134, 62, 255],
                [232, 194, 72, 255],
                [76, 176, 98, 255],
                [58, 156, 168, 255],
                [59, 130, 246, 255],
                [124, 92, 224, 255],
                [198, 84, 162, 255],
            ],
            sv_tex: None,
            sv_cached_hue: -1.0,
            hue_tex: None,
        }
    }
}

impl ColorState {
    pub fn set_primary_rgba(&mut self, rgba: [u8; 4]) {
        self.primary = rgba;
        let (h, s, v) = rgb_to_hsv(rgba[0], rgba[1], rgba[2]);
        if s > 0.001 {
            self.hue = h;
        }
        self.sat = s;
        self.val = v;
        self.alpha = rgba[3];
        self.hex_input = format_hex(rgba);
    }

    pub fn record_used_color(&mut self, rgba: [u8; 4]) {
        if rgba[3] == 0 {
            return;
        }
        if let Some(pos) = self.recent.iter().position(|c| *c == rgba) {
            self.recent.remove(pos);
        }
        self.recent.insert(0, rgba);
        if self.recent.len() > 16 {
            self.recent.truncate(16);
        }
    }

    pub fn swap_slots(&mut self) {
        std::mem::swap(&mut self.primary, &mut self.secondary);
        self.set_primary_rgba(self.primary);
    }

    fn sync_from_hsva(&mut self) {
        let [r, g, b] = hsv_to_rgb(self.hue, self.sat, self.val);
        self.primary = [r, g, b, self.alpha];
        self.hex_input = format_hex(self.primary);
    }

    pub fn ui(&mut self, ui: &mut Ui, theme: &ThemeColors, lang: Language, swap_hotkey: &str) {
        let s = lang.strings();
        let available_w = ui.available_width().max(120.0);
        let sv_height = (available_w * 0.62).clamp(110.0, 160.0);
        let bar_width = 14.0;
        let gap = 6.0;
        let sv_width = (available_w - bar_width - gap).max(90.0);

        self.ensure_textures(ui.ctx());

        // Квадрат Saturation/Value + вертикальная полоса Hue
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            let (sv_rect, sv_resp) =
                ui.allocate_exact_size(Vec2::new(sv_width, sv_height), Sense::click_and_drag());
            if let Some(ref tex) = self.sv_tex {
                ui.painter().image(
                    tex.id(),
                    sv_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.painter().rect_stroke(
                sv_rect,
                8.0,
                egui::Stroke::new(1.0, theme.outline_variant),
                egui::StrokeKind::Inside,
            );

            if (sv_resp.dragged() || sv_resp.clicked())
                && let Some(pos) = sv_resp.interact_pointer_pos()
            {
                self.sat = ((pos.x - sv_rect.min.x) / sv_rect.width()).clamp(0.0, 1.0);
                self.val = (1.0 - (pos.y - sv_rect.min.y) / sv_rect.height()).clamp(0.0, 1.0);
                self.sync_from_hsva();
            }

            let cursor = Pos2::new(
                sv_rect.min.x + self.sat * sv_rect.width(),
                sv_rect.min.y + (1.0 - self.val) * sv_rect.height(),
            );
            ui.painter()
                .circle_stroke(cursor, 5.0, egui::Stroke::new(1.5, Color32::BLACK));
            ui.painter()
                .circle_stroke(cursor, 4.0, egui::Stroke::new(1.5, Color32::WHITE));

            // Hue bar
            let (hue_rect, hue_resp) =
                ui.allocate_exact_size(Vec2::new(bar_width, sv_height), Sense::click_and_drag());
            if let Some(ref tex) = self.hue_tex {
                ui.painter().image(
                    tex.id(),
                    hue_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.painter().rect_stroke(
                hue_rect,
                7.0,
                egui::Stroke::new(1.0, theme.outline_variant),
                egui::StrokeKind::Inside,
            );

            if (hue_resp.dragged() || hue_resp.clicked())
                && let Some(pos) = hue_resp.interact_pointer_pos()
            {
                self.hue = ((pos.y - hue_rect.min.y) / hue_rect.height()).clamp(0.0, 0.9999);
                self.sync_from_hsva();
            }

            let hy = hue_rect.min.y + self.hue * hue_rect.height();
            ui.painter().line_segment(
                [
                    Pos2::new(hue_rect.min.x - 1.0, hy),
                    Pos2::new(hue_rect.max.x + 1.0, hy),
                ],
                egui::Stroke::new(2.0, Color32::WHITE),
            );
        });

        ui.add_space(4.0);

        // Полоса Alpha + слоты Primary/Secondary + Hex
        ui.horizontal(|ui| {
            // Primary & Secondary
            let swatch_size = Vec2::splat(22.0);
            let (p_rect, p_resp) = ui.allocate_exact_size(swatch_size, Sense::click());
            draw_rgba_swatch(ui, theme, p_rect, self.primary, true);
            p_resp.on_hover_text(s.primary_color);

            let swap_tip = format!("{} ({swap_hotkey})", s.swap_colors);
            if icon_button(ui, theme, IconId::SwapColors, 22.0, 13.0, false, true)
                .on_hover_text(&swap_tip)
                .clicked()
            {
                self.swap_slots();
            }

            let (s_rect, s_resp) = ui.allocate_exact_size(swatch_size, Sense::click());
            draw_rgba_swatch(ui, theme, s_rect, self.secondary, false);
            if s_resp.on_hover_text(s.secondary_color).clicked() {
                self.swap_slots();
            }

            ui.add_space(4.0);

            let hex_resp = ui.add(
                egui::TextEdit::singleline(&mut self.hex_input)
                    .desired_width(68.0)
                    .font(egui::TextStyle::Monospace),
            );
            if hex_resp.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(parsed) = parse_hex(&self.hex_input) {
                    self.set_primary_rgba(parsed);
                } else {
                    self.hex_input = format_hex(self.primary);
                }
            }
        });

        ui.add_space(2.0);

        // Непрозрачность цвета (Alpha)
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(s.alpha_label)
                    .color(theme.on_surface_variant)
                    .size(11.5),
            );
            let mut a = self.alpha as f32;
            let slider_w = (ui.available_width() - 40.0).max(60.0);
            if m3_slider_f32(ui, theme, &mut a, 0.0..=255.0, slider_w).changed() {
                self.alpha = a.round().clamp(0.0, 255.0) as u8;
                self.sync_from_hsva();
            }
            ui.label(
                egui::RichText::new(format!("{:>3}%", ((self.alpha as u32 * 100) / 255)))
                    .monospace()
                    .color(theme.on_surface)
                    .size(11.5),
            );
        });

        ui.add_space(4.0);

        // Палитра (16 базовых + до 8 недавних)
        draw_swatch_grid(ui, theme, s.palette_title, &self.palette.clone(), |c| {
            self.set_primary_rgba(c);
        });

        if !self.recent.is_empty() {
            ui.add_space(3.0);
            let recent = self.recent.clone();
            draw_swatch_grid(ui, theme, s.recent_title, &recent, |c| {
                self.set_primary_rgba(c);
            });
        }
    }

    fn ensure_textures(&mut self, ctx: &egui::Context) {
        if self.hue_tex.is_none() {
            let h = 128;
            let mut pixels = Vec::with_capacity(h);
            for y in 0..h {
                let hue = y as f32 / (h - 1) as f32;
                let [r, g, b] = hsv_to_rgb(hue, 1.0, 1.0);
                pixels.push(Color32::from_rgb(r, g, b));
            }
            let img = ColorImage::new([1, h], pixels);
            self.hue_tex = Some(ctx.load_texture("hue_bar", img, TextureOptions::LINEAR));
        }

        if self.sv_tex.is_none() || (self.sv_cached_hue - self.hue).abs() > 0.002 {
            let size = 96;
            let mut pixels = Vec::with_capacity(size * size);
            for y in 0..size {
                let val = 1.0 - (y as f32 / (size - 1) as f32);
                for x in 0..size {
                    let sat = x as f32 / (size - 1) as f32;
                    let [r, g, b] = hsv_to_rgb(self.hue, sat, val);
                    pixels.push(Color32::from_rgb(r, g, b));
                }
            }
            let img = ColorImage::new([size, size], pixels);
            match self.sv_tex {
                Some(ref mut tex) => tex.set(img, TextureOptions::LINEAR),
                None => {
                    self.sv_tex = Some(ctx.load_texture("sv_square", img, TextureOptions::LINEAR));
                }
            }
            self.sv_cached_hue = self.hue;
        }
    }
}

fn draw_swatch_grid(
    ui: &mut Ui,
    theme: &ThemeColors,
    title: &str,
    colors: &[[u8; 4]],
    mut on_pick: impl FnMut([u8; 4]),
) {
    ui.label(
        egui::RichText::new(title)
            .color(theme.text_muted)
            .size(11.0),
    );
    let cols = 8;
    let cell = 17.0;
    let gap = 3.0;

    for row in colors.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &c in row {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(cell), Sense::click());
                draw_rgba_swatch(ui, theme, rect, c, false);
                if resp.hovered() {
                    ui.painter().rect_stroke(
                        rect,
                        2.0,
                        egui::Stroke::new(1.0, Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }
                if resp.clicked() {
                    on_pick(c);
                }
            }
        });
    }
}

fn draw_rgba_swatch(ui: &mut Ui, theme: &ThemeColors, rect: Rect, rgba: [u8; 4], active: bool) {
    ui.painter()
        .rect_filled(rect, 6.0, theme.surface_container_high);
    let inner = rect.shrink(1.5);
    ui.painter().rect_filled(
        inner,
        4.5,
        Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]),
    );
    if active {
        ui.painter().rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(2.0, theme.primary),
            egui::StrokeKind::Inside,
        );
    } else {
        ui.painter().rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, theme.outline_variant),
            egui::StrokeKind::Inside,
        );
    }
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h = if delta < 1e-5 {
        0.0
    } else if (max - rf).abs() < 1e-5 {
        ((gf - bf) / delta).rem_euclid(6.0) / 6.0
    } else if (max - gf).abs() < 1e-5 {
        (((bf - rf) / delta) + 2.0) / 6.0
    } else {
        (((rf - gf) / delta) + 4.0) / 6.0
    };

    let s = if max < 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let sector = h6.floor() as i32;
    let f = h6 - sector as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    let (r, g, b) = match sector {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

fn format_hex(c: [u8; 4]) -> String {
    if c[3] == 255 {
        format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3])
    }
}

fn parse_hex(input: &str) -> Option<[u8; 4]> {
    let clean = input.trim().trim_start_matches('#');
    match clean.len() {
        6 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            Some([r, g, b, 255])
        }
        8 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            let a = u8::from_str_radix(&clean[6..8], 16).ok()?;
            Some([r, g, b, a])
        }
        _ => None,
    }
}
