use std::borrow::Cow;
use egui::{Color32, Image, ImageSource, Response, Sense, Ui, Vec2};

use crate::theme::{ACCENT, BG_ACTIVE, BG_HOVER, BG_SURFACE, BORDER, BORDER_STRONG, TEXT_MUTED, TEXT_PRIMARY};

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
}

impl IconId {
    /// Возвращает источник изображения из встроенных в бинарник SVG-байтов.
    pub fn source(self) -> ImageSource<'static> {
        let (uri, bytes): (&'static str, &'static [u8]) = match self {
            Self::FilePlus => ("bytes://file-plus.svg", include_bytes!("../assets/icons/file-plus.svg")),
            Self::FolderOpen => ("bytes://folder-open.svg", include_bytes!("../assets/icons/folder-open.svg")),
            Self::Save => ("bytes://save.svg", include_bytes!("../assets/icons/save.svg")),
            Self::Undo => ("bytes://undo-2.svg", include_bytes!("../assets/icons/undo-2.svg")),
            Self::Redo => ("bytes://redo-2.svg", include_bytes!("../assets/icons/redo-2.svg")),
            Self::Paintbrush => ("bytes://paintbrush.svg", include_bytes!("../assets/icons/paintbrush.svg")),
            Self::Eraser => ("bytes://eraser.svg", include_bytes!("../assets/icons/eraser.svg")),
            Self::PaintBucket => ("bytes://paint-bucket.svg", include_bytes!("../assets/icons/paint-bucket.svg")),
            Self::Line => ("bytes://slash.svg", include_bytes!("../assets/icons/slash.svg")),
            Self::Square => ("bytes://square.svg", include_bytes!("../assets/icons/square.svg")),
            Self::Pipette => ("bytes://pipette.svg", include_bytes!("../assets/icons/pipette.svg")),
            Self::Selection => ("bytes://square-dashed.svg", include_bytes!("../assets/icons/square-dashed.svg")),
            Self::Shade => ("bytes://sun-medium.svg", include_bytes!("../assets/icons/sun-medium.svg")),
            Self::MirrorX => ("bytes://mirror-x.svg", include_bytes!("../assets/icons/mirror-x.svg")),
            Self::FlipY => ("bytes://flip-y.svg", include_bytes!("../assets/icons/flip-y.svg")),
            Self::Lock => ("bytes://lock.svg", include_bytes!("../assets/icons/lock.svg")),
            Self::Eye => ("bytes://eye.svg", include_bytes!("../assets/icons/eye.svg")),
            Self::EyeOff => ("bytes://eye-off.svg", include_bytes!("../assets/icons/eye-off.svg")),
            Self::Crosshair => ("bytes://crosshair.svg", include_bytes!("../assets/icons/crosshair.svg")),
            Self::Grid => ("bytes://grid-3x3.svg", include_bytes!("../assets/icons/grid-3x3.svg")),
            Self::Layers => ("bytes://layers.svg", include_bytes!("../assets/icons/layers.svg")),
            Self::Pose => ("bytes://pose.svg", include_bytes!("../assets/icons/pose.svg")),
            Self::Box3d => ("bytes://box.svg", include_bytes!("../assets/icons/box.svg")),
            Self::SplitView => ("bytes://columns-2.svg", include_bytes!("../assets/icons/columns-2.svg")),
            Self::SwapColors => ("bytes://arrow-left-right.svg", include_bytes!("../assets/icons/arrow-left-right.svg")),
            Self::Copy => ("bytes://copy.svg", include_bytes!("../assets/icons/copy.svg")),
            Self::Paste => ("bytes://clipboard-paste.svg", include_bytes!("../assets/icons/clipboard-paste.svg")),
            Self::Trash => ("bytes://trash.svg", include_bytes!("../assets/icons/trash.svg")),
            Self::ResetCamera => ("bytes://rotate-ccw.svg", include_bytes!("../assets/icons/rotate-ccw.svg")),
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

/// Рисует компактную квадратную кнопку с SVG-иконкой (для тулбаров и панели инструментов).
pub fn icon_button(
    ui: &mut Ui,
    icon: IconId,
    button_size: f32,
    icon_size: f32,
    selected: bool,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let desired_size = Vec2::splat(button_size);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired_size, sense);

    if ui.is_rect_visible(rect) {
        let bg_color = if !enabled {
            BG_SURFACE
        } else if selected {
            BG_ACTIVE
        } else if response.hovered() {
            BG_HOVER
        } else {
            BG_SURFACE
        };

        let border_color = if selected {
            ACCENT
        } else if response.hovered() && enabled {
            BORDER_STRONG
        } else {
            BORDER
        };

        let tint = if !enabled {
            Color32::from_rgb(65, 65, 75)
        } else if selected {
            TEXT_PRIMARY
        } else if response.hovered() {
            TEXT_PRIMARY
        } else {
            TEXT_MUTED
        };

        ui.painter().rect(
            rect,
            4.0,
            bg_color,
            egui::Stroke::new(1.0, border_color),
            egui::StrokeKind::Inside,
        );

        let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
        icon.image(icon_size, tint).paint_at(ui, icon_rect);
    }

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Рисует лёгкую кнопку-иконку без фона (для строк Outliner: глаз, изоляция).
pub fn inline_icon_button(
    ui: &mut Ui,
    icon: IconId,
    size: f32,
    active: bool,
    tint_active: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size + 4.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 3.0, BG_HOVER);
        }
        let tint = if active {
            tint_active
        } else if response.hovered() {
            TEXT_PRIMARY
        } else {
            Color32::from_rgb(78, 78, 90)
        };
        let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
        icon.image(size, tint).paint_at(ui, icon_rect);
    }
    response.on_hover_text(tooltip)
}
