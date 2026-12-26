use egui::{Color32, CornerRadius, Frame, Margin, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::theme::{ThemeColors, apply_state_layer, blend_color};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M3ButtonKind {
    Filled,
    FilledTonal,
    Outlined,
    Text,
}

/// Кнопка в стиле Material Design 3 (капсульная форма, state-layer и мягкое нажатие).
pub fn m3_button(
    ui: &mut Ui,
    theme: &ThemeColors,
    label: &str,
    kind: M3ButtonKind,
    enabled: bool,
    min_width: f32,
) -> Response {
    let font = egui::FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.on_surface);
    let height = 34.0;
    let desired = egui::vec2((galley.size().x + 28.0).max(min_width), height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t =
            ctx.animate_bool_with_time(resp.id.with("m3_hover"), resp.hovered() && enabled, 0.14);
        let press_t = ctx.animate_bool_with_time(
            resp.id.with("m3_press"),
            resp.is_pointer_button_down_on() && enabled,
            0.08,
        );

        let (base_bg, state_tint, base_fg, stroke) = match kind {
            M3ButtonKind::Filled => (
                theme.primary,
                theme.on_primary,
                theme.on_primary,
                Stroke::NONE,
            ),
            M3ButtonKind::FilledTonal => (
                theme.secondary_container,
                theme.on_secondary_container,
                theme.on_secondary_container,
                Stroke::NONE,
            ),
            M3ButtonKind::Outlined => (
                Color32::TRANSPARENT,
                theme.on_surface,
                theme.primary,
                Stroke::new(1.0, theme.outline),
            ),
            M3ButtonKind::Text => (
                Color32::TRANSPARENT,
                theme.primary,
                theme.primary,
                Stroke::NONE,
            ),
        };

        let bg = if !enabled {
            match kind {
                M3ButtonKind::Filled | M3ButtonKind::FilledTonal => {
                    blend_color(theme.surface_container, theme.on_surface, 0.08)
                }
                M3ButtonKind::Outlined | M3ButtonKind::Text => Color32::TRANSPARENT,
            }
        } else {
            let state_opacity = hover_t * 0.10 + press_t * 0.08;
            if base_bg == Color32::TRANSPARENT {
                Color32::from_rgba_unmultiplied(
                    state_tint.r(),
                    state_tint.g(),
                    state_tint.b(),
                    (255.0 * state_opacity).round() as u8,
                )
            } else {
                apply_state_layer(base_bg, state_tint, state_opacity)
            }
        };

        let fg = if enabled {
            base_fg
        } else {
            theme.text_disabled
        };

        let draw_rect = rect.shrink(press_t * 0.7);
        let radius = draw_rect.height() * 0.5;
        ui.painter()
            .rect(draw_rect, radius, bg, stroke, egui::StrokeKind::Inside);
        ui.painter().text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font,
            fg,
        );
    }

    resp
}

/// Положение сегмента внутри связанной группы Material 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentPosition {
    Only,
    First,
    Middle,
    Last,
}

impl SegmentPosition {
    pub fn from_index(index: usize, len: usize) -> Self {
        match (index == 0, index + 1 == len) {
            (true, true) => Self::Only,
            (true, false) => Self::First,
            (false, true) => Self::Last,
            (false, false) => Self::Middle,
        }
    }

    fn is_first(self) -> bool {
        matches!(self, Self::First | Self::Only)
    }

    fn is_last(self) -> bool {
        matches!(self, Self::Last | Self::Only)
    }
}

/// Отдельный сегмент в группе связанных сегмент-кнопок Material 3 Expressive.
pub fn m3_segment_item(
    ui: &mut Ui,
    theme: &ThemeColors,
    label: &str,
    selected: bool,
    position: SegmentPosition,
    height: f32,
    min_width: f32,
) -> Response {
    let font = egui::FontId::proportional(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.on_surface);
    let desired = egui::vec2((galley.size().x + 20.0).max(min_width), height);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t = ctx.animate_bool_with_time(resp.id.with("seg_hover"), resp.hovered(), 0.14);
        let active_t = ctx.animate_bool_with_time(resp.id.with("seg_active"), selected, 0.16);
        let press_t = ctx.animate_bool_with_time(
            resp.id.with("seg_press"),
            resp.is_pointer_button_down_on(),
            0.08,
        );

        let idle_bg = theme.surface_container_high;
        let hover_bg = apply_state_layer(idle_bg, theme.on_surface, 0.08);
        let base_bg = blend_color(idle_bg, hover_bg, hover_t);
        let active_bg = apply_state_layer(
            theme.secondary_container,
            theme.on_secondary_container,
            hover_t * 0.08,
        );
        let bg = blend_color(base_bg, active_bg, active_t);

        let fg = blend_color(
            theme.on_surface_variant,
            theme.on_secondary_container,
            active_t.max(hover_t * 0.55),
        );

        let outer = (height * 0.5).round() as u8;
        let inner = if selected { 10 } else { 5 };
        let corners = CornerRadius {
            nw: if position.is_first() { outer } else { inner },
            sw: if position.is_first() { outer } else { inner },
            ne: if position.is_last() { outer } else { inner },
            se: if position.is_last() { outer } else { inner },
        };

        let draw_rect = rect.shrink(press_t * 0.5);
        ui.painter().rect_filled(draw_rect, corners, bg);
        ui.painter().text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font,
            fg,
        );
    }

    resp
}

/// Переключатель Material Design 3 (Switch) с подписью.
pub fn m3_switch(ui: &mut Ui, theme: &ThemeColors, value: &mut bool, label: &str) -> Response {
    let track_size = Vec2::new(40.0, 22.0);
    let font = egui::FontId::proportional(13.0);
    let has_label = !label.is_empty();
    let label_galley = if has_label {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_owned(), font.clone(), theme.on_surface),
        )
    } else {
        None
    };

    let total_w = track_size.x
        + label_galley
            .as_ref()
            .map(|g| 10.0 + g.size().x)
            .unwrap_or(0.0);
    let total_h = track_size.y.max(24.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::click());

    if resp.clicked() {
        *value = !*value;
    }

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let on_t = ctx.animate_bool_with_time(resp.id.with("sw_on"), *value, 0.16);
        let hover_t = ctx.animate_bool_with_time(resp.id.with("sw_hover"), resp.hovered(), 0.12);
        let press_t = ctx.animate_bool_with_time(
            resp.id.with("sw_press"),
            resp.is_pointer_button_down_on(),
            0.08,
        );

        let track_rect = Rect::from_min_size(
            egui::pos2(rect.left(), rect.center().y - track_size.y * 0.5),
            track_size,
        );
        let track_bg = blend_color(theme.surface_container_highest, theme.primary, on_t);
        let track_stroke_col = blend_color(theme.outline, theme.primary, on_t);
        let track_stroke_w = (1.0 - on_t) * 1.3;

        ui.painter().rect(
            track_rect,
            track_size.y * 0.5,
            track_bg,
            Stroke::new(track_stroke_w, track_stroke_col),
            egui::StrokeKind::Inside,
        );

        // Ползунок M3 увеличивается при включении и при нажатии
        let base_thumb_d = 12.0 + on_t * 4.0 + press_t * 2.0;
        let thumb_r = base_thumb_d * 0.5;
        let x_off = track_rect.left() + 11.0;
        let x_on = track_rect.right() - 11.0;
        let thumb_center = egui::pos2(x_off + (x_on - x_off) * on_t, track_rect.center().y);

        if hover_t > 0.01 {
            let halo_col = if *value {
                theme.primary
            } else {
                theme.on_surface
            };
            ui.painter().circle_filled(
                thumb_center,
                14.0,
                Color32::from_rgba_unmultiplied(
                    halo_col.r(),
                    halo_col.g(),
                    halo_col.b(),
                    (28.0 * hover_t).round() as u8,
                ),
            );
        }

        let thumb_col = blend_color(theme.outline, theme.on_primary, on_t);
        ui.painter().circle_filled(thumb_center, thumb_r, thumb_col);

        if let Some(galley) = label_galley {
            let text_pos = egui::pos2(
                track_rect.right() + 10.0,
                rect.center().y - galley.size().y * 0.5,
            );
            ui.painter().galley(text_pos, galley, theme.on_surface);
        }
    }

    resp
}

/// Выразительный слайдер Material Design 3 для значений типа `f32`.
pub fn m3_slider_f32(
    ui: &mut Ui,
    theme: &ThemeColors,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
) -> Response {
    let height = 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());

    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(f32::EPSILON);

    if (resp.dragged() || resp.clicked())
        && ui.is_enabled()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let pad = 6.0;
        let track_w = (rect.width() - pad * 2.0).max(1.0);
        let t = ((pos.x - (rect.left() + pad)) / track_w).clamp(0.0, 1.0);
        *value = min + t * span;
    }

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t = ctx.animate_bool_with_time(resp.id.with("sl_hover"), resp.hovered(), 0.12);
        let drag_t = ctx.animate_bool_with_time(resp.id.with("sl_drag"), resp.dragged(), 0.08);

        let pad = 6.0;
        let track_left = rect.left() + pad;
        let track_right = rect.right() - pad;
        let cy = rect.center().y;
        let norm = ((*value - min) / span).clamp(0.0, 1.0);
        let thumb_x = track_left + (track_right - track_left) * norm;

        let track_h = 6.0;
        let gap = 4.0;

        // Активная часть дорожки слева от ползунка
        let active_end = (thumb_x - gap).max(track_left);
        if active_end > track_left + 1.0 {
            let active_rect = Rect::from_min_max(
                egui::pos2(track_left, cy - track_h * 0.5),
                egui::pos2(active_end, cy + track_h * 0.5),
            );
            ui.painter()
                .rect_filled(active_rect, track_h * 0.5, theme.primary);
        }

        // Неактивная часть дорожки справа от ползунка
        let inactive_start = (thumb_x + gap).min(track_right);
        if track_right > inactive_start + 1.0 {
            let inactive_rect = Rect::from_min_max(
                egui::pos2(inactive_start, cy - track_h * 0.5),
                egui::pos2(track_right, cy + track_h * 0.5),
            );
            ui.painter().rect_filled(
                inactive_rect,
                track_h * 0.5,
                theme.surface_container_highest,
            );
        }

        // Выразительный вертикальный ползунок M3 Expressive
        let thumb_w = 4.0 - drag_t * 0.8 + hover_t * 0.5;
        let thumb_h = 16.0 + drag_t * 3.0;
        let thumb_rect =
            Rect::from_center_size(egui::pos2(thumb_x, cy), Vec2::new(thumb_w, thumb_h));
        ui.painter()
            .rect_filled(thumb_rect, thumb_w * 0.5, theme.primary);
    }

    resp
}

/// Фрейм карточки в стиле Material Design 3.
pub fn m3_card_frame(theme: &ThemeColors) -> Frame {
    Frame::new()
        .fill(theme.surface_container)
        .stroke(Stroke::new(1.0, theme.outline_variant))
        .corner_radius(18.0)
        .inner_margin(Margin::same(18))
}
