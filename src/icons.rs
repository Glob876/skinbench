use egui::{Color32, Image, ImageSource, Response, Sense, Ui, Vec2};
use std::borrow::Cow;

use crate::theme::{ThemeColors, apply_state_layer, blend_color};

/// Идентификаторы всех встроенных SVG-иконок интерфейса.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconId {
    FilePlus,
    FolderOpen,
    Save,
    Undo,
    Redo,
    Paintbrush,
    Eraser,
    PaintBucket,
    Line,
    Square,
    Pipette,
    Selection,
    Shade,
    MirrorX,
    FlipY,
    Lock,
    Eye,
    EyeOff,
    Crosshair,
    Grid,
    Layers,
    Pose,
    Box3d,
    SplitView,
    SwapColors,
    Copy,
    Paste,
    Trash,
    ResetCamera,
    Settings,
    Home,
}

impl IconId {
    /// Возвращает источник изображения из встроенных в бинарник SVG-байтов.
    pub fn source(self) -> ImageSource<'static> {
        let (uri, bytes): (&'static str, &'static [u8]) = match self {
            Self::FilePlus => (
                "bytes://file-plus.svg",
                include_bytes!("../assets/icons/file-plus.svg"),
            ),
            Self::FolderOpen => (
                "bytes://folder-open.svg",
                include_bytes!("../assets/icons/folder-open.svg"),
            ),
            Self::Save => (
                "bytes://save.svg",
                include_bytes!("../assets/icons/save.svg"),
            ),
            Self::Undo => (
                "bytes://undo-2.svg",
                include_bytes!("../assets/icons/undo-2.svg"),
            ),
            Self::Redo => (
                "bytes://redo-2.svg",
                include_bytes!("../assets/icons/redo-2.svg"),
            ),
            Self::Paintbrush => (
                "bytes://paintbrush.svg",
                include_bytes!("../assets/icons/paintbrush.svg"),
            ),
            Self::Eraser => (
                "bytes://eraser.svg",
                include_bytes!("../assets/icons/eraser.svg"),
            ),
            Self::PaintBucket => (
                "bytes://paint-bucket.svg",
                include_bytes!("../assets/icons/paint-bucket.svg"),
            ),
            Self::Line => (
                "bytes://slash.svg",
                include_bytes!("../assets/icons/slash.svg"),
            ),
            Self::Square => (
                "bytes://square.svg",
                include_bytes!("../assets/icons/square.svg"),
            ),
            Self::Pipette => (
                "bytes://pipette.svg",
                include_bytes!("../assets/icons/pipette.svg"),
            ),
            Self::Selection => (
                "bytes://square-dashed.svg",
                include_bytes!("../assets/icons/square-dashed.svg"),
            ),
            Self::Shade => (
                "bytes://sun-medium.svg",
                include_bytes!("../assets/icons/sun-medium.svg"),
            ),
            Self::MirrorX => (
                "bytes://mirror-x.svg",
                include_bytes!("../assets/icons/mirror-x.svg"),
            ),
            Self::FlipY => (
                "bytes://flip-y.svg",
                include_bytes!("../assets/icons/flip-y.svg"),
            ),
            Self::Lock => (
                "bytes://lock.svg",
                include_bytes!("../assets/icons/lock.svg"),
            ),
            Self::Eye => ("bytes://eye.svg", include_bytes!("../assets/icons/eye.svg")),
            Self::EyeOff => (
                "bytes://eye-off.svg",
                include_bytes!("../assets/icons/eye-off.svg"),
            ),
            Self::Crosshair => (
                "bytes://crosshair.svg",
                include_bytes!("../assets/icons/crosshair.svg"),
            ),
            Self::Grid => (
                "bytes://grid-3x3.svg",
                include_bytes!("../assets/icons/grid-3x3.svg"),
            ),
            Self::Layers => (
                "bytes://layers.svg",
                include_bytes!("../assets/icons/layers.svg"),
            ),
            Self::Pose => (
                "bytes://pose.svg",
                include_bytes!("../assets/icons/pose.svg"),
            ),
            Self::Box3d => ("bytes://box.svg", include_bytes!("../assets/icons/box.svg")),
            Self::SplitView => (
                "bytes://columns-2.svg",
                include_bytes!("../assets/icons/columns-2.svg"),
            ),
            Self::SwapColors => (
                "bytes://arrow-left-right.svg",
                include_bytes!("../assets/icons/arrow-left-right.svg"),
            ),
            Self::Copy => (
                "bytes://copy.svg",
                include_bytes!("../assets/icons/copy.svg"),
            ),
            Self::Paste => (
                "bytes://clipboard-paste.svg",
                include_bytes!("../assets/icons/clipboard-paste.svg"),
            ),
            Self::Trash => (
                "bytes://trash.svg",
                include_bytes!("../assets/icons/trash.svg"),
            ),
            Self::ResetCamera => (
                "bytes://rotate-ccw.svg",
                include_bytes!("../assets/icons/rotate-ccw.svg"),
            ),
            Self::Settings => (
                "bytes://settings.svg",
                include_bytes!("../assets/icons/settings.svg"),
            ),
            Self::Home => (
                "bytes://home.svg",
                include_bytes!("../assets/icons/home.svg"),
            ),
        };

        ImageSource::Bytes {
            uri: Cow::Borrowed(uri),
            bytes: egui::load::Bytes::Static(bytes),
        }
    }

    pub fn image(self, size: f32, tint: Color32) -> Image<'static> {
        Image::new(self.source())
            .fit_to_exact_size(Vec2::splat(size))
            .tint(tint)
    }
}

/// Рисует кнопку с SVG-иконкой в стиле Material Design 3 (без жёстких рамок, с тональным контейнером).
pub fn icon_button(
    ui: &mut Ui,
    theme: &ThemeColors,
    icon: IconId,
    button_size: f32,
    icon_size: f32,
    selected: bool,
    enabled: bool,
) -> Response {
    let desired_size = Vec2::splat(button_size);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired_size, sense);

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t = ctx.animate_bool_with_time(
            response.id.with("hover"),
            response.hovered() && enabled,
            0.14,
        );
        let active_t = ctx.animate_bool_with_time(response.id.with("active"), selected, 0.16);
        let press_t = ctx.animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on() && enabled,
            0.08,
        );

        let idle_bg = theme.surface_container_high;
        let hover_bg = apply_state_layer(idle_bg, theme.on_surface, 0.08);
        let base_bg = if enabled {
            blend_color(idle_bg, hover_bg, hover_t)
        } else {
            theme.surface_container_low
        };
        let selected_bg = apply_state_layer(
            theme.secondary_container,
            theme.on_secondary_container,
            hover_t * 0.08,
        );
        let bg_color = blend_color(base_bg, selected_bg, active_t);

        let tint = if !enabled {
            theme.text_disabled
        } else {
            let idle_or_hover = blend_color(theme.on_surface_variant, theme.on_surface, hover_t);
            blend_color(idle_or_hover, theme.on_secondary_container, active_t)
        };

        let visual_rect = rect.shrink(press_t * 0.8);
        let radius = (button_size * 0.36).min(14.0);
        ui.painter().rect_filled(visual_rect, radius, bg_color);

        let animated_icon_size = icon_size * (1.0 - press_t * 0.06);
        let icon_rect =
            egui::Rect::from_center_size(visual_rect.center(), Vec2::splat(animated_icon_size));
        icon.image(animated_icon_size, tint).paint_at(ui, icon_rect);
    }

    response
}

/// Кнопка инструмента для левой панели Navigation Rail с капсульным индикатором M3.
pub fn rail_icon_button(
    ui: &mut Ui,
    theme: &ThemeColors,
    icon: IconId,
    width: f32,
    height: f32,
    icon_size: f32,
    selected: bool,
) -> Response {
    let desired_size = Vec2::new(width, height);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t =
            ctx.animate_bool_with_time(response.id.with("rail_hover"), response.hovered(), 0.14);
        let active_t = ctx.animate_bool_with_time(response.id.with("rail_active"), selected, 0.18);
        let press_t = ctx.animate_bool_with_time(
            response.id.with("rail_press"),
            response.is_pointer_button_down_on(),
            0.08,
        );

        let draw_rect = rect.shrink(press_t * 0.7);
        let pill_radius = draw_rect.height() * 0.5;

        if hover_t > 0.01 && active_t < 0.99 {
            let hover_alpha = (22.0 * hover_t * (1.0 - active_t)).round() as u8;
            let hover_fill = Color32::from_rgba_unmultiplied(
                theme.on_surface.r(),
                theme.on_surface.g(),
                theme.on_surface.b(),
                hover_alpha,
            );
            ui.painter().rect_filled(draw_rect, pill_radius, hover_fill);
        }

        if active_t > 0.01 {
            // Индикатор плавно расширяется от центра при активации, как в M3 Navigation Rail
            let indicator_w = draw_rect.width() * (0.45 + 0.55 * active_t);
            let indicator_rect = egui::Rect::from_center_size(
                draw_rect.center(),
                Vec2::new(indicator_w, draw_rect.height()),
            );
            let fill = Color32::from_rgba_unmultiplied(
                theme.secondary_container.r(),
                theme.secondary_container.g(),
                theme.secondary_container.b(),
                (255.0 * active_t).round() as u8,
            );
            ui.painter().rect_filled(indicator_rect, pill_radius, fill);
        }

        let idle_or_hover = blend_color(theme.on_surface_variant, theme.on_surface, hover_t);
        let tint = blend_color(idle_or_hover, theme.on_secondary_container, active_t);
        let animated_size = icon_size * (1.0 - press_t * 0.06);
        let icon_rect =
            egui::Rect::from_center_size(draw_rect.center(), Vec2::splat(animated_size));
        icon.image(animated_size, tint).paint_at(ui, icon_rect);
    }

    response
}

/// Рисует лёгкую кнопку-иконку без фона (для строк Outliner: глаз, изоляция).
pub fn inline_icon_button(
    ui: &mut Ui,
    theme: &ThemeColors,
    icon: IconId,
    size: f32,
    active: bool,
    tint_active: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size + 6.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t =
            ctx.animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.14);
        let active_t = ctx.animate_bool_with_time(response.id.with("active"), active, 0.16);
        let press_t = ctx.animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );

        if hover_t > 0.01 {
            let hover_bg = Color32::from_rgba_unmultiplied(
                theme.on_surface.r(),
                theme.on_surface.g(),
                theme.on_surface.b(),
                (24.0 * hover_t).round() as u8,
            );
            ui.painter()
                .rect_filled(rect, rect.height() * 0.5, hover_bg);
        }
        let idle_or_hover = blend_color(theme.text_disabled, theme.on_surface, hover_t);
        let tint = blend_color(idle_or_hover, tint_active, active_t);
        let animated_size = size * (1.0 - press_t * 0.08);
        let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(animated_size));
        icon.image(animated_size, tint).paint_at(ui, icon_rect);
    }
    response.on_hover_text(tooltip)
}
