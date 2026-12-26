use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Style, Visuals};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemePreset {
    #[default]
    OledBlack,
    DarkSlate,
    Light,
    Custom,
}

impl ThemePreset {
    pub fn id(self) -> &'static str {
        match self {
            Self::OledBlack => "oled_black",
            Self::DarkSlate => "dark_slate",
            Self::Light => "light",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "oled_black" => Some(Self::OledBlack),
            "dark_slate" => Some(Self::DarkSlate),
            "light" => Some(Self::Light),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

pub const DEFAULT_ACCENT: Color32 = Color32::from_rgb(28, 178, 92);

pub const ACCENT_PRESETS: &[(Color32, &str)] = &[
    (Color32::from_rgb(28, 178, 92), "Emerald"),
    (Color32::from_rgb(59, 130, 246), "Blue"),
    (Color32::from_rgb(139, 92, 246), "Purple"),
    (Color32::from_rgb(245, 158, 11), "Amber"),
    (Color32::from_rgb(239, 68, 68), "Red"),
    (Color32::from_rgb(6, 182, 212), "Cyan"),
];

/// Цветовая схема приложения с ролями Material Design 3 (Material You).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeColors {
    // Базовые совместимые поля
    pub bg_viewport: Color32,
    pub bg_panel: Color32,
    pub bg_surface: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub accent: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,
    pub overlay_label: Color32,
    pub danger: Color32,

    // Роли поверхностей и акцентов Material Design 3
    pub surface: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    pub scrim: Color32,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::from_preset(ThemePreset::OledBlack, DEFAULT_ACCENT)
    }
}

impl ThemeColors {
    pub fn from_preset(preset: ThemePreset, accent: Color32) -> Self {
        let mut colors = match preset {
            ThemePreset::OledBlack | ThemePreset::Custom => Self {
                bg_viewport: Color32::from_rgb(0, 0, 0),
                bg_panel: Color32::from_rgb(12, 14, 13),
                bg_surface: Color32::from_rgb(20, 23, 21),
                bg_hover: Color32::from_rgb(30, 35, 32),
                bg_active: Color32::from_rgb(20, 56, 35),
                border: Color32::from_rgb(38, 43, 40),
                border_strong: Color32::from_rgb(66, 74, 69),
                accent,
                text_primary: Color32::from_rgb(230, 235, 231),
                text_muted: Color32::from_rgb(162, 171, 165),
                text_disabled: Color32::from_rgb(92, 100, 95),
                overlay_label: Color32::from_rgb(136, 228, 168),
                danger: Color32::from_rgb(242, 139, 130),
                surface: Color32::from_rgb(0, 0, 0),
                surface_container_low: Color32::from_rgb(12, 14, 13),
                surface_container: Color32::from_rgb(20, 23, 21),
                surface_container_high: Color32::from_rgb(29, 33, 31),
                surface_container_highest: Color32::from_rgb(40, 45, 42),
                on_surface: Color32::from_rgb(230, 235, 231),
                on_surface_variant: Color32::from_rgb(162, 171, 165),
                primary: accent,
                on_primary: Color32::BLACK,
                primary_container: Color32::from_rgb(16, 62, 36),
                on_primary_container: Color32::from_rgb(186, 245, 206),
                secondary_container: Color32::from_rgb(34, 49, 40),
                on_secondary_container: Color32::from_rgb(208, 232, 216),
                outline: Color32::from_rgb(76, 84, 79),
                outline_variant: Color32::from_rgb(38, 43, 40),
                error_container: Color32::from_rgb(96, 26, 26),
                on_error_container: Color32::from_rgb(249, 212, 210),
                scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 175),
            },
            ThemePreset::DarkSlate => Self {
                bg_viewport: Color32::from_rgb(17, 19, 24),
                bg_panel: Color32::from_rgb(25, 28, 34),
                bg_surface: Color32::from_rgb(33, 37, 45),
                bg_hover: Color32::from_rgb(44, 49, 60),
                bg_active: Color32::from_rgb(38, 60, 48),
                border: Color32::from_rgb(56, 62, 74),
                border_strong: Color32::from_rgb(86, 94, 110),
                accent,
                text_primary: Color32::from_rgb(228, 231, 238),
                text_muted: Color32::from_rgb(166, 173, 186),
                text_disabled: Color32::from_rgb(102, 110, 124),
                overlay_label: Color32::from_rgb(136, 228, 168),
                danger: Color32::from_rgb(242, 146, 146),
                surface: Color32::from_rgb(17, 19, 24),
                surface_container_low: Color32::from_rgb(24, 27, 33),
                surface_container: Color32::from_rgb(31, 35, 43),
                surface_container_high: Color32::from_rgb(40, 45, 55),
                surface_container_highest: Color32::from_rgb(51, 57, 69),
                on_surface: Color32::from_rgb(228, 231, 238),
                on_surface_variant: Color32::from_rgb(166, 173, 186),
                primary: accent,
                on_primary: Color32::BLACK,
                primary_container: Color32::from_rgb(32, 64, 52),
                on_primary_container: Color32::from_rgb(198, 238, 214),
                secondary_container: Color32::from_rgb(46, 54, 68),
                on_secondary_container: Color32::from_rgb(218, 226, 240),
                outline: Color32::from_rgb(84, 92, 108),
                outline_variant: Color32::from_rgb(50, 56, 68),
                error_container: Color32::from_rgb(102, 32, 36),
                on_error_container: Color32::from_rgb(252, 214, 216),
                scrim: Color32::from_rgba_unmultiplied(6, 8, 12, 168),
            },
            ThemePreset::Light => Self {
                bg_viewport: Color32::from_rgb(247, 249, 252),
                bg_panel: Color32::from_rgb(239, 242, 248),
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_hover: Color32::from_rgb(228, 234, 244),
                bg_active: Color32::from_rgb(210, 236, 220),
                border: Color32::from_rgb(206, 213, 224),
                border_strong: Color32::from_rgb(148, 158, 174),
                accent,
                text_primary: Color32::from_rgb(26, 28, 32),
                text_muted: Color32::from_rgb(86, 94, 108),
                text_disabled: Color32::from_rgb(154, 162, 174),
                overlay_label: Color32::from_rgb(16, 128, 64),
                danger: Color32::from_rgb(186, 26, 26),
                surface: Color32::from_rgb(247, 249, 252),
                surface_container_low: Color32::from_rgb(239, 242, 248),
                surface_container: Color32::from_rgb(233, 237, 244),
                surface_container_high: Color32::from_rgb(225, 231, 240),
                surface_container_highest: Color32::from_rgb(217, 224, 235),
                on_surface: Color32::from_rgb(26, 28, 32),
                on_surface_variant: Color32::from_rgb(86, 94, 108),
                primary: accent,
                on_primary: Color32::WHITE,
                primary_container: Color32::from_rgb(204, 242, 218),
                on_primary_container: Color32::from_rgb(8, 56, 28),
                secondary_container: Color32::from_rgb(216, 226, 242),
                on_secondary_container: Color32::from_rgb(24, 34, 50),
                outline: Color32::from_rgb(132, 142, 158),
                outline_variant: Color32::from_rgb(204, 210, 222),
                error_container: Color32::from_rgb(255, 218, 214),
                on_error_container: Color32::from_rgb(65, 0, 2),
                scrim: Color32::from_rgba_unmultiplied(16, 20, 28, 120),
            },
        };
        colors.recompute_derived();
        colors
    }

    pub fn is_dark(&self) -> bool {
        let lum = relative_luminance(self.bg_panel);
        lum < 0.25
    }

    pub fn set_accent(&mut self, accent: Color32) {
        self.accent = accent;
        self.recompute_derived();
    }

    /// Пересчитывает тональные поверхности и роли Material Design 3 от текущего seed-акцента.
    pub fn recompute_derived(&mut self) {
        let dark = self.is_dark();

        self.surface = self.bg_viewport;
        self.on_surface = self.text_primary;
        self.on_surface_variant = self.text_muted;

        // В тёмной теме M3 primary чуть осветлён для комфортного контраста на тёмных поверхностях
        self.primary = if dark {
            blend_color(self.accent, Color32::WHITE, 0.16)
        } else {
            blend_color(self.accent, Color32::BLACK, 0.08)
        };
        self.on_primary = if relative_luminance(self.primary) > 0.36 {
            Color32::from_rgb(14, 18, 16)
        } else {
            Color32::WHITE
        };

        if dark {
            let is_oled = self.bg_viewport == Color32::BLACK;
            let base_low = if is_oled {
                Color32::from_rgb(10, 12, 11)
            } else {
                Color32::from_rgb(22, 25, 31)
            };
            let base_mid = if is_oled {
                Color32::from_rgb(17, 20, 18)
            } else {
                Color32::from_rgb(29, 33, 41)
            };
            let base_high = if is_oled {
                Color32::from_rgb(26, 30, 28)
            } else {
                Color32::from_rgb(38, 43, 53)
            };
            let base_highest = if is_oled {
                Color32::from_rgb(36, 41, 38)
            } else {
                Color32::from_rgb(48, 54, 66)
            };

            // Лёгкая тонировка поверхностей в цвет акцента (Material You tonal tint)
            self.surface_container_low = blend_color(base_low, self.accent, 0.035);
            self.surface_container = blend_color(base_mid, self.accent, 0.045);
            self.surface_container_high = blend_color(base_high, self.accent, 0.055);
            self.surface_container_highest = blend_color(base_highest, self.accent, 0.07);

            self.bg_panel = self.surface_container_low;
            self.bg_surface = self.surface_container_high;
            self.bg_hover = blend_color(self.surface_container_highest, Color32::WHITE, 0.06);

            self.primary_container = blend_color(self.surface_container, self.accent, 0.30);
            self.on_primary_container = blend_color(self.accent, Color32::WHITE, 0.72);

            self.secondary_container = blend_color(self.surface_container_high, self.accent, 0.22);
            self.on_secondary_container = blend_color(self.accent, Color32::WHITE, 0.76);

            self.outline_variant =
                blend_color(self.surface_container_highest, Color32::WHITE, 0.07);
            self.outline = blend_color(self.surface_container_highest, Color32::WHITE, 0.24);
            self.border = self.outline_variant;
            self.border_strong = self.outline;

            self.error_container = Color32::from_rgb(94, 28, 30);
            self.on_error_container = Color32::from_rgb(255, 212, 212);
            self.scrim = Color32::from_rgba_unmultiplied(0, 0, 0, 175);
        } else {
            let base_low = Color32::from_rgb(239, 242, 247);
            let base_mid = Color32::from_rgb(233, 237, 244);
            let base_high = Color32::from_rgb(225, 230, 239);
            let base_highest = Color32::from_rgb(216, 222, 233);

            self.surface_container_low = blend_color(base_low, self.accent, 0.03);
            self.surface_container = blend_color(base_mid, self.accent, 0.04);
            self.surface_container_high = blend_color(base_high, self.accent, 0.05);
            self.surface_container_highest = blend_color(base_highest, self.accent, 0.06);

            self.bg_panel = self.surface_container_low;
            self.bg_surface = Color32::WHITE;
            self.bg_hover = blend_color(self.surface_container_high, self.accent, 0.06);

            self.primary_container = blend_color(Color32::WHITE, self.accent, 0.22);
            self.on_primary_container = blend_color(self.accent, Color32::BLACK, 0.62);

            self.secondary_container = blend_color(self.surface_container_high, self.accent, 0.16);
            self.on_secondary_container = blend_color(self.accent, Color32::BLACK, 0.56);

            self.outline_variant = Color32::from_rgb(206, 212, 224);
            self.outline = Color32::from_rgb(138, 146, 160);
            self.border = self.outline_variant;
            self.border_strong = self.outline;

            self.error_container = Color32::from_rgb(255, 218, 214);
            self.on_error_container = Color32::from_rgb(72, 8, 10);
            self.scrim = Color32::from_rgba_unmultiplied(16, 20, 28, 120);
        }

        self.bg_active = self.secondary_container;
        self.overlay_label = if dark {
            blend_color(self.accent, Color32::WHITE, 0.45)
        } else {
            blend_color(self.accent, Color32::BLACK, 0.26)
        };
        self.text_disabled = blend_color(self.surface_container, self.text_muted, 0.45);
    }
}

pub fn relative_luminance(color: Color32) -> f32 {
    let linear = |c: u8| -> f32 {
        let s = f32::from(c) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

pub fn blend_color(base: Color32, target: Color32, t: f32) -> Color32 {
    let clamped = t.clamp(0.0, 1.0);
    let inv = 1.0 - clamped;
    let r = (f32::from(base.r()) * inv + f32::from(target.r()) * clamped).round() as u8;
    let g = (f32::from(base.g()) * inv + f32::from(target.g()) * clamped).round() as u8;
    let b = (f32::from(base.b()) * inv + f32::from(target.b()) * clamped).round() as u8;
    let a = (f32::from(base.a()) * inv + f32::from(target.a()) * clamped).round() as u8;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Накладывает полупрозрачный слой состояния (Material 3 State Layer) поверх базового цвета.
pub fn apply_state_layer(base: Color32, layer_tint: Color32, opacity: f32) -> Color32 {
    blend_color(base, layer_tint, opacity)
}

/// Применяет тему Material Design 3 ко всему интерфейсу egui.
pub fn apply_theme(ctx: &egui::Context, colors: &ThemeColors) {
    let mut style: Style = (*ctx.global_style()).clone();
    let dark = colors.is_dark();
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.dark_mode = dark;
    visuals.panel_fill = colors.surface_container_low;
    visuals.window_fill = colors.surface_container;
    visuals.extreme_bg_color = colors.surface;
    visuals.faint_bg_color = colors.surface_container_high;
    visuals.code_bg_color = colors.surface_container_highest;
    visuals.override_text_color = Some(colors.on_surface);
    visuals.weak_text_color = Some(colors.on_surface_variant);
    visuals.hyperlink_color = colors.primary;

    let radius_pill = CornerRadius::same(18);
    let radius_medium = CornerRadius::same(12);
    let radius_large = CornerRadius::same(22);

    visuals.window_corner_radius = radius_large;
    visuals.menu_corner_radius = radius_medium;
    visuals.window_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 110 } else { 42 }),
    };
    visuals.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 100 } else { 36 }),
    };
    visuals.window_stroke = Stroke::new(1.0, colors.outline_variant);

    visuals.selection.bg_fill = colors.primary_container;
    visuals.selection.stroke = Stroke::new(1.5, colors.primary);

    visuals.widgets.noninteractive.bg_fill = colors.surface_container_low;
    visuals.widgets.noninteractive.weak_bg_fill = colors.surface_container_low;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors.outline_variant);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, colors.on_surface_variant);
    visuals.widgets.noninteractive.corner_radius = radius_medium;

    visuals.widgets.inactive.bg_fill = colors.surface_container_high;
    visuals.widgets.inactive.weak_bg_fill = colors.surface_container_high;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, colors.on_surface);
    visuals.widgets.inactive.corner_radius = radius_pill;

    let hover_fill = apply_state_layer(colors.surface_container_high, colors.on_surface, 0.08);
    visuals.widgets.hovered.bg_fill = hover_fill;
    visuals.widgets.hovered.weak_bg_fill = hover_fill;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, colors.outline_variant);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, colors.on_surface);
    visuals.widgets.hovered.corner_radius = radius_pill;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = colors.secondary_container;
    visuals.widgets.active.weak_bg_fill = colors.secondary_container;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, colors.on_secondary_container);
    visuals.widgets.active.corner_radius = radius_pill;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = colors.surface_container_highest;
    visuals.widgets.open.weak_bg_fill = colors.surface_container_highest;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, colors.outline_variant);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, colors.on_surface);
    visuals.widgets.open.corner_radius = radius_medium;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(7.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = Margin::same(14);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.indent = 16.0;
    style.spacing.scroll.bar_width = 7.0;
    style.interaction.tooltip_delay = 0.22;

    ctx.set_global_style(style);
}
