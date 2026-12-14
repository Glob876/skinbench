use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Style, Visuals};

pub const BG_VIEWPORT: Color32 = Color32::from_rgb(0, 0, 0);
pub const BG_PANEL: Color32 = Color32::from_rgb(6, 6, 8);
pub const BG_SURFACE: Color32 = Color32::from_rgb(15, 15, 20);
pub const BG_HOVER: Color32 = Color32::from_rgb(24, 24, 32);
pub const BG_ACTIVE: Color32 = Color32::from_rgb(24, 38, 64);
pub const BORDER: Color32 = Color32::from_rgb(28, 28, 36);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(44, 44, 56);
pub const ACCENT: Color32 = Color32::from_rgb(59, 130, 246);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(234, 234, 239);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(130, 130, 144);
pub const DANGER: Color32 = Color32::from_rgb(220, 76, 76);

/// Применяет минималистичную тёмную OLED-тему ко всему интерфейсу egui.
pub fn apply_oled_theme(ctx: &egui::Context) {
    let mut style: Style = (*ctx.global_style()).clone();
    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.panel_fill = BG_PANEL;
    visuals.window_fill = BG_PANEL;
    visuals.extreme_bg_color = BG_VIEWPORT;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.code_bg_color = BG_SURFACE;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.weak_text_color = Some(TEXT_MUTED);
    visuals.hyperlink_color = ACCENT;

    let radius_small = CornerRadius::same(4);
    let radius_medium = CornerRadius::same(6);

    visuals.window_corner_radius = radius_medium;
    visuals.menu_corner_radius = radius_small;
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);

    visuals.selection.bg_fill = BG_ACTIVE;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_MUTED);
    visuals.widgets.noninteractive.corner_radius = radius_small;

    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = radius_small;

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = radius_small;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = BG_ACTIVE;
    visuals.widgets.active.weak_bg_fill = BG_ACTIVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = radius_small;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = BG_HOVER;
    visuals.widgets.open.weak_bg_fill = BG_HOVER;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.open.corner_radius = radius_small;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(7.0, 4.0);
    style.spacing.window_margin = Margin::same(8);
    style.spacing.menu_margin = Margin::same(6);
    style.spacing.indent = 14.0;
    style.spacing.scroll.bar_width = 6.0;
    style.interaction.tooltip_delay = 0.25;

    ctx.set_global_style(style);
}
