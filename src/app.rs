use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;
use egui::{Align, Color32, Frame, Key, Layout, Margin, Pos2, Rect, Sense, Stroke};

use crate::canvas::{
    BrushShape, BucketMode, PaintTool, ShadeMode, SkinCanvas, ToolSettings,
};
use crate::color_picker::ColorState;
use crate::icons::{icon_button, inline_icon_button, IconId};
use crate::skin_model::{
    find_face_at_uv, BoxId, FaceUvRect, SkinLayer, SkinModelType, SkinPose,
};
use crate::theme::{
    apply_oled_theme, ACCENT, BG_PANEL, BG_SURFACE, BG_VIEWPORT, BORDER, DANGER, TEXT_MUTED,
    TEXT_PRIMARY,
};
use crate::uv_editor::UvEditorState;
use crate::viewport3d::{raycast_skin, OrbitCamera, RenderParams, Viewport3dState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkspaceView {
    Split,
    Only3d,
    Only2d,
}

pub struct SkinBenchApp {
    canvas: SkinCanvas,
    settings: ToolSettings,
    colors: ColorState,
    uv_editor: UvEditorState,
    camera: OrbitCamera,
    pose: SkinPose,
    visibility: [bool; 12],
    saved_visibility_before_isolate: Option<[bool; 12]>,
    isolated_box: Option<BoxId>,

    view_mode: WorkspaceView,
    show_floor_grid: bool,
    show_3d_pixel_grid: bool,

    viewport_gl: Option<Viewport3dState>,
    gl_error: Option<String>,
    current_file: Option<PathBuf>,
    status_message: Option<(String, bool)>,

    hover_uv: Option<(u32, u32)>,
    hover_box_info: Option<(BoxId, crate::skin_model::FaceDir)>,

    // Состояние активного 3D-мазка
    active_3d_stroke: bool,
    stroke_3d_start_uv: Option<(u32, u32)>,
    stroke_3d_prev_uv: Option<(u32, u32)>,
    stroke_3d_locked_face: Option<FaceUvRect>,
    stroke_3d_box_id: Option<BoxId>,
}

impl SkinBenchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        apply_oled_theme(&cc.egui_ctx);

        let canvas = SkinCanvas::new_mannequin(SkinModelType::Classic);
        let (viewport_gl, gl_error) = match cc.gl.as_ref() {
            Some(gl) => match Viewport3dState::new(gl, &canvas) {
                Ok(state) => (Some(state), None),
                Err(err) => (None, Some(err)),
            },
            None => (None, Some("OpenGL контекст не передан eframe".to_owned())),
        };

        Self {
            canvas,
            settings: ToolSettings::default(),
            colors: ColorState::default(),
            uv_editor: UvEditorState::default(),
            camera: OrbitCamera::default(),
            pose: SkinPose::Stand,
            visibility: [true; 12],
            saved_visibility_before_isolate: None,
            isolated_box: None,
            view_mode: WorkspaceView::Split,
            show_floor_grid: true,
            show_3d_pixel_grid: false,
            viewport_gl,
            gl_error,
            current_file: None,
            status_message: None,
            hover_uv: None,
            hover_box_info: None,
            active_3d_stroke: false,
            stroke_3d_start_uv: None,
            stroke_3d_prev_uv: None,
            stroke_3d_locked_face: None,
            stroke_3d_box_id: None,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;

            if ctrl && i.key_pressed(Key::Z) {
                if shift {
                    self.canvas.redo();
                } else {
                    self.canvas.undo();
                }
                return;
            }
            if ctrl && i.key_pressed(Key::Y) {
                self.canvas.redo();
                return;
            }
            if ctrl && i.key_pressed(Key::C) {
                if self.canvas.copy_selection() {
                    self.status_message = Some(("Выделение скопировано".into(), false));
                }
                return;
            }
            if ctrl && i.key_pressed(Key::V) {
                if self.canvas.paste_selection() {
                    self.status_message = Some(("Вставлено из буфера".into(), false));
                }
                return;
            }
            if ctrl && i.key_pressed(Key::S) {
                if shift {
                    self.save_as_dialog();
                } else {
                    self.save_dialog();
                }
                return;
            }
            if ctrl && i.key_pressed(Key::O) {
                self.open_dialog();
                return;
            }

            if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                self.canvas.clear_selection();
            }
            if i.key_pressed(Key::Escape) {
                self.canvas.selection = None;
            }

            if !ctrl {
                if i.key_pressed(Key::B) {
                    self.settings.tool = PaintTool::Brush;
                } else if i.key_pressed(Key::E) {
                    self.settings.tool = PaintTool::Eraser;
                } else if i.key_pressed(Key::G) {
                    self.settings.tool = PaintTool::Bucket;
                } else if i.key_pressed(Key::L) {
                    self.settings.tool = PaintTool::Line;
                } else if i.key_pressed(Key::U) {
                    self.settings.tool = PaintTool::Rectangle;
                } else if i.key_pressed(Key::D) {
                    self.settings.tool = PaintTool::Shade;
                } else if i.key_pressed(Key::I) {
                    self.settings.tool = PaintTool::Eyedropper;
                } else if i.key_pressed(Key::M) {
                    self.settings.tool = PaintTool::Selection;
                } else if i.key_pressed(Key::X) {
                    self.colors.swap_slots();
                } else if i.key_pressed(Key::OpenBracket) {
                    self.settings.brush_size = self.settings.brush_size.saturating_sub(1).max(1);
                } else if i.key_pressed(Key::CloseBracket) {
                    self.settings.brush_size = (self.settings.brush_size + 1).min(8);
                }
            }
        });
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG скин", &["png"])
            .pick_file()
        {
            match self.canvas.load_from_png(&path) {
                Ok(upgraded) => {
                    self.current_file = Some(path);
                    let msg = if upgraded {
                        "Загружен скин 64x32 и преобразован в 64x64"
                    } else {
                        "Скин загружен"
                    };
                    self.status_message = Some((msg.into(), false));
                }
                Err(err) => {
                    self.status_message = Some((err, true));
                }
            }
        }
    }

    fn save_dialog(&mut self) {
        if let Some(ref path) = self.current_file.clone() {
            match self.canvas.save_to_png(path) {
                Ok(()) => {
                    self.status_message = Some(("Сохранено".into(), false));
                }
                Err(err) => {
                    self.status_message = Some((err, true));
                }
            }
        } else {
            self.save_as_dialog();
        }
    }

    fn save_as_dialog(&mut self) {
        let default_name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("skin.png");

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("PNG скин", &["png"])
            .save_file()
        {
            match self.canvas.save_to_png(&path) {
                Ok(()) => {
                    self.current_file = Some(path);
                    self.status_message = Some(("Скин сохранён".into(), false));
                }
                Err(err) => {
                    self.status_message = Some((err, true));
                }
            }
        }
    }

    fn any_overlay_visible(&self) -> bool {
        BoxId::ALL
            .iter()
            .enumerate()
            .any(|(idx, id)| id.layer() == SkinLayer::Overlay && self.visibility[idx])
    }

    fn toggle_all_overlay(&mut self) {
        let target = !self.any_overlay_visible();
        self.isolated_box = None;
        self.saved_visibility_before_isolate = None;
        for (idx, id) in BoxId::ALL.iter().enumerate() {
            if id.layer() == SkinLayer::Overlay {
                self.visibility[idx] = target;
            }
        }
    }

    fn toggle_isolate(&mut self, target_id: BoxId) {
        if self.isolated_box == Some(target_id) {
            if let Some(prev) = self.saved_visibility_before_isolate.take() {
                self.visibility = prev;
            } else {
                self.visibility = [true; 12];
            }
            self.isolated_box = None;
        } else {
            if self.isolated_box.is_none() {
                self.saved_visibility_before_isolate = Some(self.visibility);
            }
            for (idx, id) in BoxId::ALL.iter().enumerate() {
                self.visibility[idx] = *id == target_id;
            }
            self.isolated_box = Some(target_id);
        }
    }

    fn show_all_parts(&mut self) {
        self.visibility = [true; 12];
        self.isolated_box = None;
        self.saved_visibility_before_isolate = None;
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(8, 5))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    // Меню «Новый»
                    let new_resp = icon_button(
                        ui,
                        IconId::FilePlus,
                        26.0,
                        15.0,
                        false,
                        true,
                        "Новый скин",
                    );
                    if new_resp.clicked() {
                        egui::Popup::toggle_id(ui.ctx(), new_resp.id);
                    }
                    egui::Popup::menu(&new_resp).show(|ui| {
                        if ui.button("Новый манекен (базовый)").clicked() {
                            self.canvas.reset_to_mannequin();
                            self.current_file = None;
                            ui.close();
                        }
                        if ui.button("Новый пустой (прозрачный)").clicked() {
                            self.canvas.reset_to_blank();
                            self.current_file = None;
                            ui.close();
                        }
                    });

                    if icon_button(
                        ui,
                        IconId::FolderOpen,
                        26.0,
                        15.0,
                        false,
                        true,
                        "Открыть PNG (Ctrl+O)",
                    )
                    .clicked()
                    {
                        self.open_dialog();
                    }
                    if icon_button(
                        ui,
                        IconId::Save,
                        26.0,
                        15.0,
                        false,
                        true,
                        "Сохранить PNG (Ctrl+S)",
                    )
                    .clicked()
                    {
                        self.save_dialog();
                    }

                    ui.separator();

                    if icon_button(
                        ui,
                        IconId::Undo,
                        26.0,
                        15.0,
                        false,
                        self.canvas.can_undo(),
                        "Отменить (Ctrl+Z)",
                    )
                    .clicked()
                    {
                        self.canvas.undo();
                    }
                    if icon_button(
                        ui,
                        IconId::Redo,
                        26.0,
                        15.0,
                        false,
                        self.canvas.can_redo(),
                        "Повторить (Ctrl+Y)",
                    )
                    .clicked()
                    {
                        self.canvas.redo();
                    }

                    ui.separator();

                    // Настройки активного инструмента (Blockbench-style)
                    self.draw_tool_options(ui);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if ui
                            .selectable_label(self.view_mode == WorkspaceView::Only2d, "2D")
                            .clicked()
                        {
                            self.view_mode = WorkspaceView::Only2d;
                            self.uv_editor.fit_to_view();
                        }
                        if ui
                            .selectable_label(self.view_mode == WorkspaceView::Only3d, "3D")
                            .clicked()
                        {
                            self.view_mode = WorkspaceView::Only3d;
                        }
                        if ui
                            .selectable_label(self.view_mode == WorkspaceView::Split, "2D+3D")
                            .clicked()
                        {
                            self.view_mode = WorkspaceView::Split;
                            self.uv_editor.fit_to_view();
                        }
                        ui.add(IconId::SplitView.image(14.0, TEXT_MUTED));
                    });
                });
            });
    }

    fn draw_tool_options(&mut self, ui: &mut egui::Ui) {
        match self.settings.tool {
            PaintTool::Brush | PaintTool::Eraser | PaintTool::Line | PaintTool::Shade => {
                ui.label(egui::RichText::new("Размер:").color(TEXT_MUTED).size(12.0));
                ui.add(
                    egui::DragValue::new(&mut self.settings.brush_size)
                        .range(1..=8)
                        .suffix(" px"),
                );

                if self.settings.brush_size > 1 && self.settings.tool != PaintTool::Line {
                    let is_circle = self.settings.brush_shape == BrushShape::Circle;
                    if ui.selectable_label(!is_circle, "Квадрат").clicked() {
                        self.settings.brush_shape = BrushShape::Square;
                    }
                    if ui.selectable_label(is_circle, "Круг").clicked() {
                        self.settings.brush_shape = BrushShape::Circle;
                    }
                }

                if self.settings.tool == PaintTool::Shade {
                    ui.separator();
                    for mode in [ShadeMode::Lighten, ShadeMode::Darken, ShadeMode::Noise] {
                        if ui
                            .selectable_label(self.settings.shade_mode == mode, mode.label())
                            .clicked()
                        {
                            self.settings.shade_mode = mode;
                        }
                    }
                    ui.label(egui::RichText::new("Сила:").color(TEXT_MUTED).size(12.0));
                    ui.add(egui::DragValue::new(&mut self.settings.shade_strength).range(4..=64));
                } else {
                    ui.separator();
                    let mut pct = ((self.settings.opacity as u32 * 100) / 255).clamp(1, 100);
                    ui.label(egui::RichText::new("Плотн.:").color(TEXT_MUTED).size(12.0));
                    if ui
                        .add(egui::DragValue::new(&mut pct).range(1..=100).suffix("%"))
                        .changed()
                    {
                        self.settings.opacity = ((pct * 255) / 100).clamp(1, 255) as u8;
                    }
                }
            }
            PaintTool::Bucket => {
                for mode in [
                    BucketMode::Connected,
                    BucketMode::Face,
                    BucketMode::Element,
                    BucketMode::GlobalColor,
                ] {
                    if ui
                        .selectable_label(self.settings.bucket_mode == mode, mode.label())
                        .clicked()
                    {
                        self.settings.bucket_mode = mode;
                    }
                }
                if matches!(
                    self.settings.bucket_mode,
                    BucketMode::Connected | BucketMode::GlobalColor
                ) {
                    ui.label(egui::RichText::new("Допуск:").color(TEXT_MUTED).size(12.0));
                    ui.add(egui::DragValue::new(&mut self.settings.bucket_tolerance).range(0..=80));
                }
            }
            PaintTool::Rectangle => {
                if ui
                    .selectable_label(self.settings.rect_filled, "Залитый")
                    .clicked()
                {
                    self.settings.rect_filled = true;
                }
                if ui
                    .selectable_label(!self.settings.rect_filled, "Контур")
                    .clicked()
                {
                    self.settings.rect_filled = false;
                }
            }
            PaintTool::Eyedropper => {
                ui.label(
                    egui::RichText::new("Кликните по 3D-модели или 2D-развёртке (либо Alt+ЛКМ)")
                        .color(TEXT_MUTED)
                        .size(12.0),
                );
            }
            PaintTool::Selection => {
                ui.label(
                    egui::RichText::new("Выделите область на 2D-холсте (Ctrl+C / Ctrl+V / Del)")
                        .color(TEXT_MUTED)
                        .size(12.0),
                );
            }
        }

        ui.separator();

        if icon_button(
            ui,
            IconId::MirrorX,
            24.0,
            14.0,
            self.settings.mirror_x,
            true,
            "Зеркальное рисование по X (симметрия)",
        )
        .clicked()
        {
            self.settings.mirror_x = !self.settings.mirror_x;
        }

        if icon_button(
            ui,
            IconId::Lock,
            24.0,
            14.0,
            self.settings.lock_face,
            true,
            "Ограничить кисть текущей гранью (UV Lock)",
        )
        .clicked()
        {
            self.settings.lock_face = !self.settings.lock_face;
        }

        let ov_resp = ui.selectable_label(self.settings.overwrite_alpha, "Перезапись альфы");
        if ov_resp
            .on_hover_text("Заменять цвет вместе с альфой вместо смешивания")
            .clicked()
        {
            self.settings.overwrite_alpha = !self.settings.overwrite_alpha;
        }
    }

    fn draw_left_panels(&mut self, ui: &mut egui::Ui) {
        // Узкая полоса инструментов
        egui::Panel::left("toolbox")
            .resizable(false)
            .exact_size(42.0)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(5, 8))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    let tools = [
                        (PaintTool::Brush, IconId::Paintbrush),
                        (PaintTool::Eraser, IconId::Eraser),
                        (PaintTool::Bucket, IconId::PaintBucket),
                        (PaintTool::Line, IconId::Line),
                        (PaintTool::Rectangle, IconId::Square),
                        (PaintTool::Shade, IconId::Shade),
                        (PaintTool::Eyedropper, IconId::Pipette),
                        (PaintTool::Selection, IconId::Selection),
                    ];
                    for (tool, icon) in tools {
                        let selected = self.settings.tool == tool;
                        if icon_button(ui, icon, 30.0, 16.0, selected, true, tool.label()).clicked()
                        {
                            self.settings.tool = tool;
                        }
                    }
                });
            });

        // Outliner — части тела и 2-й слой
        egui::Panel::left("outliner")
            .resizable(true)
            .default_size(196.0)
            .min_size(164.0)
            .max_size(260.0)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::same(8))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("ЧАСТИ ТЕЛА")
                            .size(11.0)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let all_vis = self.visibility.iter().all(|v| *v);
                        if ui
                            .add_enabled(
                                !all_vis || self.isolated_box.is_some(),
                                egui::Button::new(egui::RichText::new("Все").size(11.0)),
                            )
                            .on_hover_text("Показать все части и слои")
                            .clicked()
                        {
                            self.show_all_parts();
                        }

                        let ov_vis = self.any_overlay_visible();
                        if icon_button(
                            ui,
                            IconId::Layers,
                            20.0,
                            12.0,
                            ov_vis,
                            true,
                            "Вкл/выкл весь 2-й слой (Overlay)",
                        )
                        .clicked()
                        {
                            self.toggle_all_overlay();
                        }
                    });
                });

                ui.add_space(4.0);

                let pairs = [
                    (BoxId::Head, BoxId::Hat),
                    (BoxId::Torso, BoxId::Jacket),
                    (BoxId::RightArm, BoxId::RightSleeve),
                    (BoxId::LeftArm, BoxId::LeftSleeve),
                    (BoxId::RightLeg, BoxId::RightPant),
                    (BoxId::LeftLeg, BoxId::LeftPant),
                ];

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (base_id, overlay_id) in pairs {
                        self.draw_outliner_row(ui, base_id, false);
                        self.draw_outliner_row(ui, overlay_id, true);
                        ui.add_space(2.0);
                    }
                });
            });
    }

    fn draw_outliner_row(&mut self, ui: &mut egui::Ui, box_id: BoxId, is_overlay: bool) {
        let idx = BoxId::ALL
            .iter()
            .position(|id| *id == box_id)
            .expect("valid BoxId");
        let visible = self.visibility[idx];
        let isolated = self.isolated_box == Some(box_id);

        ui.horizontal(|ui| {
            if is_overlay {
                ui.add_space(12.0);
            }

            let label_color = if !visible {
                Color32::from_rgb(80, 80, 92)
            } else if is_overlay {
                Color32::from_rgb(154, 192, 255)
            } else {
                TEXT_PRIMARY
            };

            let prefix = if is_overlay { "• " } else { "" };
            ui.label(
                egui::RichText::new(format!("{prefix}{}", box_id.label()))
                    .size(12.5)
                    .color(label_color),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;

                let eye_icon = if visible { IconId::Eye } else { IconId::EyeOff };
                if inline_icon_button(
                    ui,
                    eye_icon,
                    13.0,
                    visible,
                    TEXT_PRIMARY,
                    if visible {
                        "Скрыть"
                    } else {
                        "Показать"
                    },
                )
                .clicked()
                {
                    self.isolated_box = None;
                    self.saved_visibility_before_isolate = None;
                    self.visibility[idx] = !visible;
                }

                if inline_icon_button(
                    ui,
                    IconId::Crosshair,
                    13.0,
                    isolated,
                    ACCENT,
                    "Изолировать элемент",
                )
                .clicked()
                {
                    self.toggle_isolate(box_id);
                }
            });
        });
    }

    fn draw_right_panel(&mut self, ui: &mut egui::Ui) {
        let show_uv_here = self.view_mode == WorkspaceView::Split;
        let default_w = if show_uv_here { 290.0 } else { 220.0 };

        egui::Panel::right("right_panel")
            .resizable(true)
            .default_size(default_w)
            .min_size(205.0)
            .max_size(460.0)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::same(8))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("ЦВЕТ И ПАЛИТРА")
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);
                self.colors.ui(ui);

                if show_uv_here {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("2D РАЗВЁРТКА (64x64)")
                            .size(11.0)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(3.0);
                    self.uv_editor.ui(
                        ui,
                        &mut self.canvas,
                        &self.settings,
                        &mut self.colors,
                        &mut self.hover_uv,
                        &self.visibility,
                    );
                }
            });
    }

    fn draw_central_viewport(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_VIEWPORT).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                if self.view_mode == WorkspaceView::Only2d {
                    Frame::new()
                        .fill(BG_VIEWPORT)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            self.uv_editor.ui(
                                ui,
                                &mut self.canvas,
                                &self.settings,
                                &mut self.colors,
                                &mut self.hover_uv,
                                &self.visibility,
                            );
                        });
                    return;
                }

                // Верхняя мини-панель 3D-вьюпорта
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(8, 4))
                    .stroke(Stroke::new(1.0, BORDER))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            // Модель Classic / Slim
                            if ui
                                .selectable_label(
                                    self.canvas.model_type == SkinModelType::Classic,
                                    "Classic",
                                )
                                .on_hover_text("Классические руки 4px")
                                .clicked()
                            {
                                self.canvas.model_type = SkinModelType::Classic;
                            }
                            if ui
                                .selectable_label(
                                    self.canvas.model_type == SkinModelType::Slim,
                                    "Slim",
                                )
                                .on_hover_text("Тонкие руки 3px (Alex)")
                                .clicked()
                            {
                                self.canvas.model_type = SkinModelType::Slim;
                            }

                            ui.separator();

                            // Поза
                            ui.add(IconId::Pose.image(14.0, TEXT_MUTED));
                            for pose in [SkinPose::Stand, SkinPose::Walk, SkinPose::TPose] {
                                if ui
                                    .selectable_label(self.pose == pose, pose.label())
                                    .clicked()
                                {
                                    self.pose = pose;
                                }
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if icon_button(
                                    ui,
                                    IconId::ResetCamera,
                                    22.0,
                                    13.0,
                                    false,
                                    true,
                                    "Сбросить камеру 3D",
                                )
                                .clicked()
                                {
                                    self.camera.reset();
                                }
                                if icon_button(
                                    ui,
                                    IconId::Box3d,
                                    22.0,
                                    13.0,
                                    self.show_floor_grid,
                                    true,
                                    "Сетка пола",
                                )
                                .clicked()
                                {
                                    self.show_floor_grid = !self.show_floor_grid;
                                }
                                if icon_button(
                                    ui,
                                    IconId::Grid,
                                    22.0,
                                    13.0,
                                    self.show_3d_pixel_grid,
                                    true,
                                    "Сетка пикселей на 3D-модели",
                                )
                                .clicked()
                                {
                                    self.show_3d_pixel_grid = !self.show_3d_pixel_grid;
                                }
                                let ov_vis = self.any_overlay_visible();
                                if icon_button(
                                    ui,
                                    IconId::Layers,
                                    22.0,
                                    13.0,
                                    ov_vis,
                                    true,
                                    "Показать/скрыть 2-й слой (шляпа, куртка, рукава, штаны)",
                                )
                                .clicked()
                                {
                                    self.toggle_all_overlay();
                                }
                            });
                        });
                    });

                let rect = ui.available_rect_before_wrap();
                let response = ui.allocate_rect(rect, Sense::click_and_drag());

                self.handle_3d_interaction(ui, &response, rect);

                if let Some(ref gl_state) = self.viewport_gl {
                    let pixels = Arc::new(self.canvas.pixels.clone());
                    let params = RenderParams {
                        camera: self.camera.clone(),
                        model_type: self.canvas.model_type,
                        pose: self.pose,
                        visibility: self.visibility,
                        show_grid: self.show_floor_grid,
                        show_pixel_grid: self.show_3d_pixel_grid,
                        hover_px: self.hover_uv,
                    };
                    let cb = gl_state.paint_callback(rect, params, pixels, self.canvas.version);
                    ui.painter_at(rect).add(cb);
                } else {
                    ui.painter().rect_filled(rect, 0.0, BG_VIEWPORT);
                    let err_text = self
                        .gl_error
                        .as_deref()
                        .unwrap_or("OpenGL (glow) недоступен");
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        err_text,
                        egui::FontId::proportional(13.0),
                        DANGER,
                    );
                }
            });
    }

    fn handle_3d_interaction(&mut self, ui: &egui::Ui, response: &egui::Response, rect: Rect) {
        // Зум колёсиком
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                let factor = (1.0 - scroll * 0.0022).clamp(0.75, 1.35);
                self.camera.distance = (self.camera.distance * factor).clamp(12.0, 120.0);
            }
        }

        let shift = ui.input(|i| i.modifiers.shift);
        // Панорамирование: СКМ или Shift + ПКМ
        if response.dragged_by(egui::PointerButton::Middle)
            || (shift && response.dragged_by(egui::PointerButton::Secondary))
        {
            let delta = response.drag_delta();
            let view = self.camera.view_matrix();
            let right = glam::Vec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
            let up = glam::Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
            let pan_speed = self.camera.distance * 0.0014;
            self.camera.target -= right * (delta.x * pan_speed);
            self.camera.target += up * (delta.y * pan_speed);
        } else if response.dragged_by(egui::PointerButton::Secondary) {
            // Орбита камеры ПКМ
            let delta = response.drag_delta();
            self.camera.yaw -= delta.x * 0.008;
            self.camera.pitch = (self.camera.pitch + delta.y * 0.008).clamp(-1.48, 1.48);
        }

        // Raycast под курсором
        let alt_held = ui.input(|i| i.modifiers.alt);
        let skip_transparent_overlay =
            alt_held || self.settings.tool == PaintTool::Eyedropper;

        let hit = response.hover_pos().and_then(|pos| {
            let (origin, dir) = self.camera.screen_ray(pos, rect);
            raycast_skin(
                origin,
                dir,
                self.canvas.model_type,
                self.pose,
                &self.visibility,
                &self.canvas,
                skip_transparent_overlay,
            )
        });

        if let Some(ref h) = hit {
            self.hover_uv = Some((h.u, h.v));
            self.hover_box_info = Some((h.box_id, h.face));
        } else if response.hovered() {
            self.hover_uv = None;
            self.hover_box_info = None;
        }

        // Если ЛКМ нажата мимо модели (на пустом чёрном фоне) — вращаем камеру, как в Blockbench!
        let primary_down = response.is_pointer_button_down_on()
            && ui.input(|i| i.pointer.primary_down());
        let primary_pressed = response.hovered() && ui.input(|i| i.pointer.primary_pressed());

        if primary_pressed && hit.is_none() && !self.active_3d_stroke {
            // Начало вращения ЛКМ по пустому пространству
            self.stroke_3d_box_id = None;
        }

        if !self.active_3d_stroke
            && response.dragged_by(egui::PointerButton::Primary)
            && self.stroke_3d_box_id.is_none()
            && self.settings.tool != PaintTool::Selection
        {
            let delta = response.drag_delta();
            self.camera.yaw -= delta.x * 0.008;
            self.camera.pitch = (self.camera.pitch + delta.y * 0.008).clamp(-1.48, 1.48);
            return;
        }

        // Пипетка (или Alt+ЛКМ)
        if alt_held || self.settings.tool == PaintTool::Eyedropper {
            if primary_pressed || (primary_down && self.settings.tool == PaintTool::Eyedropper) {
                if let Some(ref h) = hit {
                    let c = self.canvas.pixel(h.u, h.v);
                    if c[3] > 0 {
                        self.colors.set_primary_rgba(c);
                    }
                }
            }
            if !primary_down {
                self.active_3d_stroke = false;
                self.stroke_3d_box_id = None;
            }
            return;
        }

        if primary_pressed {
            if let Some(ref h) = hit {
                match self.settings.tool {
                    PaintTool::Bucket => {
                        self.canvas
                            .apply_bucket(h.u, h.v, self.colors.primary, &self.settings);
                        self.colors.record_used_color(self.colors.primary);
                    }
                    PaintTool::Selection => {
                        self.status_message = Some((
                            "Инструмент выделения работает на 2D-развёртке справа".into(),
                            false,
                        ));
                    }
                    PaintTool::Brush
                    | PaintTool::Eraser
                    | PaintTool::Shade
                    | PaintTool::Line
                    | PaintTool::Rectangle => {
                        self.active_3d_stroke = true;
                        self.stroke_3d_start_uv = Some((h.u, h.v));
                        self.stroke_3d_prev_uv = Some((h.u, h.v));
                        self.stroke_3d_locked_face =
                            find_face_at_uv(h.u, h.v, self.canvas.model_type);
                        self.stroke_3d_box_id = Some(h.box_id);
                        self.canvas.begin_stroke();

                        match self.settings.tool {
                            PaintTool::Line => {
                                self.canvas.preview_line(
                                    (h.u, h.v),
                                    (h.u, h.v),
                                    self.colors.primary,
                                    &self.settings,
                                    self.stroke_3d_locked_face,
                                );
                            }
                            PaintTool::Rectangle => {
                                self.canvas.preview_rect(
                                    (h.u, h.v),
                                    (h.u, h.v),
                                    self.colors.primary,
                                    &self.settings,
                                    self.stroke_3d_locked_face,
                                );
                            }
                            _ => {
                                self.canvas.apply_stroke_segment(
                                    None,
                                    (h.u, h.v),
                                    self.colors.primary,
                                    &self.settings,
                                    self.stroke_3d_locked_face,
                                );
                            }
                        }

                        if self.settings.tool != PaintTool::Eraser
                            && self.settings.tool != PaintTool::Shade
                        {
                            self.colors.record_used_color(self.colors.primary);
                        }
                    }
                    PaintTool::Eyedropper => {}
                }
            }
        } else if self.active_3d_stroke && primary_down {
            if let Some(ref h) = hit {
                // При lock_face привязываемся к начальной грани при начале мазка,
                // а если lock_face выключен, разрешаем плавный переход на соседнюю грань
                let allow_hit = !self.settings.lock_face
                    || self
                        .stroke_3d_locked_face
                        .map_or(true, |f| f.contains(h.u, h.v));

                if allow_hit {
                    match self.settings.tool {
                        PaintTool::Line => {
                            if let Some(start) = self.stroke_3d_start_uv {
                                self.canvas.preview_line(
                                    start,
                                    (h.u, h.v),
                                    self.colors.primary,
                                    &self.settings,
                                    self.stroke_3d_locked_face,
                                );
                            }
                        }
                        PaintTool::Rectangle => {
                            if let Some(start) = self.stroke_3d_start_uv {
                                self.canvas.preview_rect(
                                    start,
                                    (h.u, h.v),
                                    self.colors.primary,
                                    &self.settings,
                                    self.stroke_3d_locked_face,
                                );
                            }
                        }
                        PaintTool::Brush | PaintTool::Eraser | PaintTool::Shade => {
                            let same_face = self
                                .stroke_3d_prev_uv
                                .and_then(|(pu, pv)| find_face_at_uv(pu, pv, self.canvas.model_type))
                                .map_or(false, |f| f.contains(h.u, h.v));
                            let prev = if same_face {
                                self.stroke_3d_prev_uv
                            } else {
                                None
                            };
                            let face_lock = if self.settings.lock_face {
                                self.stroke_3d_locked_face
                            } else {
                                find_face_at_uv(h.u, h.v, self.canvas.model_type)
                            };
                            self.canvas.apply_stroke_segment(
                                prev,
                                (h.u, h.v),
                                self.colors.primary,
                                &self.settings,
                                face_lock,
                            );
                            self.stroke_3d_prev_uv = Some((h.u, h.v));
                        }
                        _ => {}
                    }
                }
            }
        } else if !primary_down {
            if self.active_3d_stroke {
                self.canvas.end_stroke();
            }
            self.active_3d_stroke = false;
            self.stroke_3d_start_uv = None;
            self.stroke_3d_prev_uv = None;
            self.stroke_3d_locked_face = None;
            self.stroke_3d_box_id = None;
        }
    }

    fn draw_status_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("status_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(10, 4))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let file_name = self
                        .current_file
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("Новый скин");
                    let dirty_mark = if self.canvas.dirty { " *" } else { "" };
                    ui.label(
                        egui::RichText::new(format!("{file_name}{dirty_mark}"))
                            .size(11.5)
                            .color(TEXT_PRIMARY),
                    );

                    ui.separator();

                    ui.label(
                        egui::RichText::new(self.canvas.model_type.label())
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );

                    if let Some((u, v)) = self.hover_uv {
                        ui.separator();
                        let part_str = if let Some((b_id, face)) = self.hover_box_info {
                            format!("{} • {} • ", b_id.label(), face.label())
                        } else if let Some(rect) = find_face_at_uv(u, v, self.canvas.model_type) {
                            format!("{} • {} • ", rect.box_id.label(), rect.face.label())
                        } else {
                            String::new()
                        };
                        ui.label(
                            egui::RichText::new(format!("{part_str}UV ({u}, {v})"))
                                .size(11.5)
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                    }

                    if let Some((ref msg, is_err)) = self.status_message {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let col = if is_err { DANGER } else { ACCENT };
                            ui.label(egui::RichText::new(msg).size(11.5).color(col));
                        });
                    }
                });
            });
    }
}

impl eframe::App for SkinBenchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_shortcuts(&ctx);
        self.draw_top_bar(ui);
        self.draw_status_bar(ui);
        self.draw_left_panels(ui);
        self.draw_right_panel(ui);
        self.draw_central_viewport(ui);

        let _ = (BG_SURFACE, Pos2::ZERO);
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if let (Some(gl), Some(state)) = (gl, self.viewport_gl.as_ref()) {
            state.destroy(gl);
        }
    }
}
