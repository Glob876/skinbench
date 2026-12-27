use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use eframe::egui;
use egui::{Align, Color32, Frame, Key, Layout, Margin, Pos2, Rect, Sense, Stroke};

use crate::blur::BackdropBlurState;

use crate::canvas::{BrushShape, BucketMode, PaintTool, ShadeMode, SkinCanvas, ToolSettings};
use crate::color_picker::ColorState;
use crate::i18n::Language;
use crate::icons::{IconId, icon_button, inline_icon_button, rail_icon_button};
use crate::m3::{
    M3ButtonKind, SegmentPosition, m3_button, m3_card_frame, m3_segment_item, m3_switch,
};
use crate::settings::{AppSettings, HotkeyAction, capture_pressed_key};
use crate::skin_model::{BoxId, FaceUvRect, SkinLayer, SkinModelType, SkinPose, find_face_at_uv};
use crate::theme::{ACCENT_PRESETS, ThemeColors, ThemePreset, apply_theme, blend_color};
use crate::uv_editor::{UvEditorFrame, UvEditorState};
use crate::viewport3d::{OrbitCamera, RenderParams, Viewport3dState, raycast_skin};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Hotkeys,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkspaceView {
    Split,
    Only3d,
    Only2d,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingAction {
    NewMannequin,
    NewBlank,
    OpenFile,
    ReturnToMenu,
    CloseWindow,
}

enum FileDialogKind {
    Open,
    SaveAs { after_save: Option<PendingAction> },
}

struct PendingFileDialog {
    kind: FileDialogKind,
    rx: mpsc::Receiver<Option<PathBuf>>,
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
    blur_gl: Option<BackdropBlurState>,
    gl_error: Option<String>,
    current_file: Option<PathBuf>,
    status_message: Option<(String, bool)>,

    // Главное меню и недавние файлы
    in_main_menu: bool,
    has_active_document: bool,
    menu_model_type: SkinModelType,
    recent_previews: HashMap<PathBuf, Option<egui::TextureHandle>>,

    hover_uv: Option<(u32, u32)>,
    hover_box_info: Option<(BoxId, crate::skin_model::FaceDir)>,

    // Состояние активного 3D-мазка
    active_3d_stroke: bool,
    stroke_3d_start_uv: Option<(u32, u32)>,
    stroke_3d_prev_uv: Option<(u32, u32)>,
    stroke_3d_prev_screen_pos: Option<Pos2>,
    stroke_3d_locked_face: Option<FaceUvRect>,
    stroke_3d_box_id: Option<BoxId>,
    stroke_3d_locked_layer: Option<SkinLayer>,
    orbiting_3d_primary: bool,

    // Асинхронные системные диалоги и предупреждения о несохранённых изменениях
    pending_dialog: Option<PendingFileDialog>,
    unsaved_prompt: Option<PendingAction>,
    allow_close: bool,
    last_window_title: String,

    // Настройки приложения
    app_settings: AppSettings,
    settings_open: bool,
    settings_tab: SettingsTab,
    listening_hotkey: Option<HotkeyAction>,
    hotkey_conflict: Option<(HotkeyAction, HotkeyAction)>,
}

impl SkinBenchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let app_settings = AppSettings::load_or_default();
        apply_theme(&cc.egui_ctx, &app_settings.theme_colors);
        let strings = app_settings.language.strings();

        let canvas = SkinCanvas::new_mannequin(SkinModelType::Classic);
        let (viewport_gl, gl_error) = match cc.gl.as_ref() {
            Some(gl) => match Viewport3dState::new(gl, &canvas) {
                Ok(state) => (Some(state), None),
                Err(err) => (None, Some(err)),
            },
            None => (None, Some(strings.opengl_context_missing.to_owned())),
        };
        let blur_gl = cc
            .gl
            .as_ref()
            .and_then(|gl| BackdropBlurState::new(gl).ok());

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
            blur_gl,
            gl_error,
            current_file: None,
            status_message: None,
            in_main_menu: true,
            has_active_document: false,
            menu_model_type: SkinModelType::Classic,
            recent_previews: HashMap::new(),
            hover_uv: None,
            hover_box_info: None,
            active_3d_stroke: false,
            stroke_3d_start_uv: None,
            stroke_3d_prev_uv: None,
            stroke_3d_prev_screen_pos: None,
            stroke_3d_locked_face: None,
            stroke_3d_box_id: None,
            stroke_3d_locked_layer: None,
            orbiting_3d_primary: false,
            pending_dialog: None,
            unsaved_prompt: None,
            allow_close: false,
            last_window_title: String::new(),
            app_settings,
            settings_open: false,
            settings_tab: SettingsTab::General,
            listening_hotkey: None,
            hotkey_conflict: None,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.unsaved_prompt.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.unsaved_prompt = None;
            }
            return;
        }

        if self.settings_open {
            if self.listening_hotkey.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.settings_open = false;
            }
            return;
        }

        if self.pending_dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }

        let hk = self.app_settings.hotkeys.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();

        let (
            undo,
            redo,
            copy,
            paste,
            save,
            save_as,
            open,
            open_settings,
            delete_sel,
            backspace_del,
            clear_sel,
            brush,
            eraser,
            bucket,
            line,
            rect,
            shade,
            eyedropper,
            selection,
            swap,
            size_down,
            size_up,
        ) = ctx.input(|i| {
            (
                hk.get(HotkeyAction::Undo).matches_pressed(i),
                hk.get(HotkeyAction::Redo).matches_pressed(i),
                hk.get(HotkeyAction::Copy).matches_pressed(i),
                hk.get(HotkeyAction::Paste).matches_pressed(i),
                hk.get(HotkeyAction::SaveFile).matches_pressed(i),
                hk.get(HotkeyAction::SaveAs).matches_pressed(i),
                hk.get(HotkeyAction::OpenFile).matches_pressed(i),
                hk.get(HotkeyAction::OpenSettings).matches_pressed(i),
                hk.get(HotkeyAction::DeleteSelection).matches_pressed(i),
                i.key_pressed(Key::Backspace)
                    && hk.get(HotkeyAction::DeleteSelection).key == Key::Delete
                    && !i.modifiers.ctrl
                    && !i.modifiers.command
                    && !i.modifiers.alt
                    && !i.modifiers.shift,
                hk.get(HotkeyAction::ClearSelection).matches_pressed(i),
                hk.get(HotkeyAction::ToolBrush).matches_pressed(i),
                hk.get(HotkeyAction::ToolEraser).matches_pressed(i),
                hk.get(HotkeyAction::ToolBucket).matches_pressed(i),
                hk.get(HotkeyAction::ToolLine).matches_pressed(i),
                hk.get(HotkeyAction::ToolRectangle).matches_pressed(i),
                hk.get(HotkeyAction::ToolShade).matches_pressed(i),
                hk.get(HotkeyAction::ToolEyedropper).matches_pressed(i),
                hk.get(HotkeyAction::ToolSelection).matches_pressed(i),
                hk.get(HotkeyAction::SwapColors).matches_pressed(i),
                hk.get(HotkeyAction::BrushSizeDown).matches_pressed(i),
                hk.get(HotkeyAction::BrushSizeUp).matches_pressed(i),
            )
        });

        if open_settings {
            self.settings_open = true;
            return;
        }
        if undo {
            self.canvas.undo();
            return;
        }
        if redo {
            self.canvas.redo();
            return;
        }
        if copy {
            if self.canvas.copy_selection() {
                self.status_message = Some((strings.selection_copied.into(), false));
            }
            return;
        }
        if paste {
            if self.canvas.paste_selection() {
                self.status_message = Some((strings.pasted_from_clipboard.into(), false));
            }
            return;
        }
        if save_as {
            self.start_save_as_dialog(ctx, None);
            return;
        }
        if save {
            self.save_or_save_as(ctx, None);
            return;
        }
        if open {
            self.request_action(ctx, PendingAction::OpenFile);
            return;
        }

        if delete_sel || backspace_del {
            self.canvas.clear_selection();
        }
        if clear_sel {
            self.canvas.selection = None;
        }

        if brush {
            self.settings.tool = PaintTool::Brush;
        } else if eraser {
            self.settings.tool = PaintTool::Eraser;
        } else if bucket {
            self.settings.tool = PaintTool::Bucket;
        } else if line {
            self.settings.tool = PaintTool::Line;
        } else if rect {
            self.settings.tool = PaintTool::Rectangle;
        } else if shade {
            self.settings.tool = PaintTool::Shade;
        } else if eyedropper {
            self.settings.tool = PaintTool::Eyedropper;
        } else if selection {
            self.settings.tool = PaintTool::Selection;
        } else if swap {
            self.colors.swap_slots();
        } else if size_down {
            self.settings.brush_size = self.settings.brush_size.saturating_sub(1).max(1);
        } else if size_up {
            self.settings.brush_size = (self.settings.brush_size + 1).min(8);
        }
    }

    fn current_file_display_name(&self) -> &str {
        self.current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or_else(|| self.app_settings.language.strings().new_skin_name)
    }

    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let file_name = self.current_file_display_name();
        let dirty_mark = if self.canvas.dirty { " *" } else { "" };
        let title = format!("SkinBench — {file_name}{dirty_mark}");
        if title != self.last_window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_window_title = title;
        }
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && (self.canvas.dirty || self.unsaved_prompt.is_some() || self.pending_dialog.is_some())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.pending_dialog.is_some() {
                let msg = self
                    .app_settings
                    .language
                    .strings()
                    .finish_system_dialog_first;
                self.status_message = Some((msg.into(), false));
            } else if self.unsaved_prompt.is_none() {
                self.unsaved_prompt = Some(PendingAction::CloseWindow);
            }
        }
    }

    fn request_action(&mut self, ctx: &egui::Context, action: PendingAction) {
        if self.pending_dialog.is_some() {
            return;
        }
        if self.canvas.dirty {
            self.unsaved_prompt = Some(action);
        } else {
            self.execute_action(ctx, action);
        }
    }

    fn execute_action(&mut self, ctx: &egui::Context, action: PendingAction) {
        let strings = self.app_settings.language.strings();
        match action {
            PendingAction::NewMannequin => {
                self.canvas.reset_to_mannequin();
                self.current_file = None;
                self.has_active_document = true;
                self.in_main_menu = false;
                self.status_message = Some((strings.created_new_mannequin.into(), false));
            }
            PendingAction::NewBlank => {
                self.canvas.reset_to_blank();
                self.current_file = None;
                self.has_active_document = true;
                self.in_main_menu = false;
                self.status_message = Some((strings.created_blank_skin.into(), false));
            }
            PendingAction::OpenFile => {
                self.start_open_dialog(ctx);
            }
            PendingAction::ReturnToMenu => {
                self.in_main_menu = true;
            }
            PendingAction::CloseWindow => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn start_open_dialog(&mut self, ctx: &egui::Context) {
        if self.pending_dialog.is_some() {
            return;
        }
        let strings = self.app_settings.language.strings();
        let dialog_title = strings.dialog_open_title;
        let dialog_filter = strings.dialog_png_filter;
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title(dialog_title)
                .add_filter(dialog_filter, &["png"])
                .pick_file();
            let _ = tx.send(path);
            ctx_clone.request_repaint();
        });
        self.pending_dialog = Some(PendingFileDialog {
            kind: FileDialogKind::Open,
            rx,
        });
    }

    fn save_or_save_as(&mut self, ctx: &egui::Context, after_save: Option<PendingAction>) {
        let lang = self.app_settings.language;
        if let Some(path) = self.current_file.clone() {
            match self.canvas.save_to_png(&path, lang) {
                Ok(()) => {
                    self.app_settings.push_recent_file(&path);
                    self.app_settings.save();
                    self.recent_previews.remove(&path);
                    self.status_message = Some((lang.strings().saved.into(), false));
                    if let Some(action) = after_save {
                        self.execute_action(ctx, action);
                    }
                }
                Err(err) => {
                    self.status_message = Some((err, true));
                }
            }
        } else {
            self.start_save_as_dialog(ctx, after_save);
        }
    }

    fn start_save_as_dialog(&mut self, ctx: &egui::Context, after_save: Option<PendingAction>) {
        if self.pending_dialog.is_some() {
            return;
        }
        let default_name = self
            .current_file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("skin.png")
            .to_owned();

        let strings = self.app_settings.language.strings();
        let dialog_title = strings.dialog_save_title;
        let dialog_filter = strings.dialog_png_filter;
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title(dialog_title)
                .set_file_name(&default_name)
                .add_filter(dialog_filter, &["png"])
                .save_file();
            let _ = tx.send(path);
            ctx_clone.request_repaint();
        });
        self.pending_dialog = Some(PendingFileDialog {
            kind: FileDialogKind::SaveAs { after_save },
            rx,
        });
    }

    fn poll_file_dialog(&mut self, ctx: &egui::Context) {
        let Some(ref pending) = self.pending_dialog else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(result) => {
                let finished = self.pending_dialog.take().expect("checked above");
                let Some(path) = result else {
                    return;
                };
                let lang = self.app_settings.language;
                let strings = lang.strings();
                match finished.kind {
                    FileDialogKind::Open => match self.canvas.load_from_png(&path, lang) {
                        Ok(upgraded) => {
                            self.app_settings.push_recent_file(&path);
                            self.app_settings.save();
                            self.recent_previews.remove(&path);
                            self.current_file = Some(path);
                            self.has_active_document = true;
                            self.in_main_menu = false;
                            let msg = if upgraded {
                                strings.loaded_64x32
                            } else {
                                strings.skin_loaded
                            };
                            self.status_message = Some((msg.into(), false));
                        }
                        Err(err) => {
                            self.status_message = Some((err, true));
                        }
                    },
                    FileDialogKind::SaveAs { after_save } => {
                        let target_path = if path.extension().is_none() {
                            path.with_extension("png")
                        } else {
                            path
                        };
                        match self.canvas.save_to_png(&target_path, lang) {
                            Ok(()) => {
                                self.app_settings.push_recent_file(&target_path);
                                self.app_settings.save();
                                self.recent_previews.remove(&target_path);
                                self.current_file = Some(target_path);
                                self.status_message = Some((strings.skin_saved.into(), false));
                                if let Some(action) = after_save {
                                    self.execute_action(ctx, action);
                                }
                            }
                            Err(err) => {
                                self.status_message = Some((err, true));
                            }
                        }
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending_dialog = None;
            }
        }
    }

    fn draw_unsaved_modal(&mut self, ctx: &egui::Context) {
        let modal_t = ctx.animate_bool_with_time(
            egui::Id::new("unsaved_modal_anim"),
            self.unsaved_prompt.is_some(),
            0.18,
        );
        let Some(action) = self.unsaved_prompt else {
            if modal_t > 0.01 {
                draw_modal_backdrop(
                    ctx,
                    self.blur_gl.as_ref(),
                    self.app_settings.enable_blur,
                    &self.app_settings.theme_colors,
                    modal_t,
                );
            }
            return;
        };

        let lang = self.app_settings.language;
        let strings = lang.strings();
        let theme = self.app_settings.theme_colors.clone();

        draw_modal_backdrop(
            ctx,
            self.blur_gl.as_ref(),
            self.app_settings.enable_blur,
            &theme,
            modal_t,
        );

        let action_desc = match action {
            PendingAction::NewMannequin | PendingAction::NewBlank => strings.action_create_new,
            PendingAction::OpenFile => strings.action_open_other,
            PendingAction::ReturnToMenu => strings.action_return_menu,
            PendingAction::CloseWindow => strings.action_close_app,
        };
        let file_name = self.current_file_display_name().to_owned();

        let modal = egui::Modal::new(egui::Id::new("unsaved_changes_modal"))
            .backdrop_color(Color32::TRANSPARENT)
            .frame(
                Frame::new()
                    .fill(theme.surface_container_high)
                    .inner_margin(Margin::same(22))
                    .stroke(Stroke::new(1.0, theme.outline_variant))
                    .corner_radius(24.0),
            );

        let modal_resp = modal.show(ctx, |ui| {
            ui.set_min_width(350.0);
            ui.set_max_width(430.0);

            ui.label(
                egui::RichText::new(strings.unsaved_title)
                    .size(17.0)
                    .strong()
                    .color(theme.on_surface),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(lang.unsaved_prompt_body(&file_name, action_desc))
                    .size(13.0)
                    .color(theme.on_surface_variant),
            );
            ui.add_space(18.0);

            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    if m3_button(
                        ui,
                        &theme,
                        strings.btn_save,
                        M3ButtonKind::Filled,
                        true,
                        0.0,
                    )
                    .clicked()
                    {
                        self.unsaved_prompt = None;
                        self.save_or_save_as(ctx, Some(action));
                    }

                    let discard_btn = egui::Button::new(
                        egui::RichText::new(strings.btn_dont_save).color(theme.on_error_container),
                    )
                    .fill(theme.error_container)
                    .corner_radius(17.0);
                    if ui.add_sized([0.0, 34.0], discard_btn).clicked() {
                        self.unsaved_prompt = None;
                        self.execute_action(ctx, action);
                    }

                    if m3_button(
                        ui,
                        &theme,
                        strings.btn_cancel,
                        M3ButtonKind::Text,
                        true,
                        0.0,
                    )
                    .clicked()
                    {
                        self.unsaved_prompt = None;
                    }
                });
            });
        });

        if modal_resp.should_close() {
            self.unsaved_prompt = None;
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
        let theme = self.app_settings.theme_colors.clone();
        let strings = self.app_settings.language.strings();
        let hk = self.app_settings.hotkeys.clone();

        egui::Panel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::symmetric(10, 6))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    // Возврат в главное меню
                    let dialog_idle = self.pending_dialog.is_none();
                    if icon_button(ui, &theme, IconId::Home, 26.0, 15.0, false, dialog_idle)
                        .on_hover_text(strings.home_tooltip)
                        .clicked()
                    {
                        self.request_action(ui.ctx(), PendingAction::ReturnToMenu);
                    }

                    ui.separator();

                    // Меню «Новый»
                    let new_resp =
                        icon_button(ui, &theme, IconId::FilePlus, 26.0, 15.0, false, dialog_idle)
                            .on_hover_text(strings.new_skin_tooltip);
                    if new_resp.clicked() {
                        egui::Popup::toggle_id(ui.ctx(), new_resp.id);
                    }
                    egui::Popup::menu(&new_resp).show(|ui| {
                        if ui.button(strings.new_mannequin).clicked() {
                            self.request_action(ui.ctx(), PendingAction::NewMannequin);
                            ui.close();
                        }
                        if ui.button(strings.new_blank).clicked() {
                            self.request_action(ui.ctx(), PendingAction::NewBlank);
                            ui.close();
                        }
                    });

                    let open_tip = format!(
                        "{} ({})",
                        strings.open_png,
                        hk.get(HotkeyAction::OpenFile).format()
                    );
                    if icon_button(
                        ui,
                        &theme,
                        IconId::FolderOpen,
                        26.0,
                        15.0,
                        false,
                        dialog_idle,
                    )
                    .on_hover_text(&open_tip)
                    .clicked()
                    {
                        self.request_action(ui.ctx(), PendingAction::OpenFile);
                    }

                    let save_tip = format!(
                        "{} ({})",
                        strings.save_png,
                        hk.get(HotkeyAction::SaveFile).format()
                    );
                    if icon_button(ui, &theme, IconId::Save, 26.0, 15.0, false, dialog_idle)
                        .on_hover_text(&save_tip)
                        .clicked()
                    {
                        self.save_or_save_as(ui.ctx(), None);
                    }

                    ui.separator();

                    let undo_tip =
                        format!("{} ({})", strings.undo, hk.get(HotkeyAction::Undo).format());
                    if icon_button(
                        ui,
                        &theme,
                        IconId::Undo,
                        26.0,
                        15.0,
                        false,
                        self.canvas.can_undo(),
                    )
                    .on_hover_text(&undo_tip)
                    .clicked()
                    {
                        self.canvas.undo();
                    }

                    let redo_tip =
                        format!("{} ({})", strings.redo, hk.get(HotkeyAction::Redo).format());
                    if icon_button(
                        ui,
                        &theme,
                        IconId::Redo,
                        26.0,
                        15.0,
                        false,
                        self.canvas.can_redo(),
                    )
                    .on_hover_text(&redo_tip)
                    .clicked()
                    {
                        self.canvas.redo();
                    }

                    ui.separator();

                    // Настройки активного инструмента (Blockbench-style)
                    self.draw_tool_options(ui);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let settings_tip = format!(
                            "{} ({})",
                            strings.settings_tooltip,
                            hk.get(HotkeyAction::OpenSettings).format()
                        );
                        if icon_button(
                            ui,
                            &theme,
                            IconId::Settings,
                            24.0,
                            14.0,
                            self.settings_open,
                            true,
                        )
                        .on_hover_text(&settings_tip)
                        .clicked()
                        {
                            self.settings_open = !self.settings_open;
                        }

                        ui.separator();

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if m3_segment_item(
                                ui,
                                &theme,
                                "2D+3D",
                                self.view_mode == WorkspaceView::Split,
                                SegmentPosition::First,
                                24.0,
                                46.0,
                            )
                            .clicked()
                            {
                                self.view_mode = WorkspaceView::Split;
                                self.uv_editor.fit_to_view();
                            }
                            if m3_segment_item(
                                ui,
                                &theme,
                                "3D",
                                self.view_mode == WorkspaceView::Only3d,
                                SegmentPosition::Middle,
                                24.0,
                                32.0,
                            )
                            .clicked()
                            {
                                self.view_mode = WorkspaceView::Only3d;
                            }
                            if m3_segment_item(
                                ui,
                                &theme,
                                "2D",
                                self.view_mode == WorkspaceView::Only2d,
                                SegmentPosition::Last,
                                24.0,
                                32.0,
                            )
                            .clicked()
                            {
                                self.view_mode = WorkspaceView::Only2d;
                                self.uv_editor.fit_to_view();
                            }
                        });
                        ui.add(IconId::SplitView.image(14.0, theme.on_surface_variant));
                    });
                });
            });
    }

    fn effective_tool(&self, ctx: &egui::Context) -> PaintTool {
        if self.unsaved_prompt.is_none()
            && self.pending_dialog.is_none()
            && !ctx.egui_wants_keyboard_input()
            && ctx.input(|i| i.modifiers.alt)
        {
            PaintTool::Eyedropper
        } else {
            self.settings.tool
        }
    }

    fn draw_tool_options(&mut self, ui: &mut egui::Ui) {
        let lang = self.app_settings.language;
        let strings = lang.strings();
        let theme = self.app_settings.theme_colors.clone();

        match self.effective_tool(ui.ctx()) {
            PaintTool::Brush | PaintTool::Eraser | PaintTool::Line | PaintTool::Shade => {
                ui.label(
                    egui::RichText::new(strings.opt_size)
                        .color(theme.text_muted)
                        .size(12.0),
                );
                ui.add(
                    egui::DragValue::new(&mut self.settings.brush_size)
                        .range(1..=8)
                        .suffix(" px"),
                );

                if self.settings.brush_size > 1 && self.settings.tool != PaintTool::Line {
                    let is_circle = self.settings.brush_shape == BrushShape::Circle;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if m3_segment_item(
                            ui,
                            &theme,
                            strings.opt_square,
                            !is_circle,
                            SegmentPosition::First,
                            23.0,
                            0.0,
                        )
                        .clicked()
                        {
                            self.settings.brush_shape = BrushShape::Square;
                        }
                        if m3_segment_item(
                            ui,
                            &theme,
                            strings.opt_circle,
                            is_circle,
                            SegmentPosition::Last,
                            23.0,
                            0.0,
                        )
                        .clicked()
                        {
                            self.settings.brush_shape = BrushShape::Circle;
                        }
                    });
                }

                if self.settings.tool == PaintTool::Shade {
                    ui.separator();
                    let modes = [ShadeMode::Lighten, ShadeMode::Darken, ShadeMode::Noise];
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (idx, mode) in modes.iter().enumerate() {
                            if m3_segment_item(
                                ui,
                                &theme,
                                mode.label(lang),
                                self.settings.shade_mode == *mode,
                                SegmentPosition::from_index(idx, modes.len()),
                                23.0,
                                0.0,
                            )
                            .clicked()
                            {
                                self.settings.shade_mode = *mode;
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new(strings.opt_strength)
                            .color(theme.text_muted)
                            .size(12.0),
                    );
                    ui.add(egui::DragValue::new(&mut self.settings.shade_strength).range(4..=64));
                } else {
                    ui.separator();
                    let mut pct = ((self.settings.opacity as u32 * 100) / 255).clamp(1, 100);
                    ui.label(
                        egui::RichText::new(strings.opt_density)
                            .color(theme.text_muted)
                            .size(12.0),
                    );
                    if ui
                        .add(egui::DragValue::new(&mut pct).range(1..=100).suffix("%"))
                        .changed()
                    {
                        self.settings.opacity = ((pct * 255) / 100).clamp(1, 255) as u8;
                    }
                }
            }
            PaintTool::Bucket => {
                let modes = [
                    BucketMode::Connected,
                    BucketMode::Face,
                    BucketMode::Element,
                    BucketMode::GlobalColor,
                ];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (idx, mode) in modes.iter().enumerate() {
                        if m3_segment_item(
                            ui,
                            &theme,
                            mode.label(lang),
                            self.settings.bucket_mode == *mode,
                            SegmentPosition::from_index(idx, modes.len()),
                            23.0,
                            0.0,
                        )
                        .clicked()
                        {
                            self.settings.bucket_mode = *mode;
                        }
                    }
                });
                if matches!(
                    self.settings.bucket_mode,
                    BucketMode::Connected | BucketMode::GlobalColor
                ) {
                    ui.label(
                        egui::RichText::new(strings.opt_tolerance)
                            .color(theme.on_surface_variant)
                            .size(12.0),
                    );
                    ui.add(egui::DragValue::new(&mut self.settings.bucket_tolerance).range(0..=80));
                }
            }
            PaintTool::Rectangle => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if m3_segment_item(
                        ui,
                        &theme,
                        strings.opt_filled,
                        self.settings.rect_filled,
                        SegmentPosition::First,
                        23.0,
                        0.0,
                    )
                    .clicked()
                    {
                        self.settings.rect_filled = true;
                    }
                    if m3_segment_item(
                        ui,
                        &theme,
                        strings.opt_outline,
                        !self.settings.rect_filled,
                        SegmentPosition::Last,
                        23.0,
                        0.0,
                    )
                    .clicked()
                    {
                        self.settings.rect_filled = false;
                    }
                });
            }
            PaintTool::Eyedropper => {
                ui.label(
                    egui::RichText::new(strings.eyedropper_hint)
                        .color(theme.text_muted)
                        .size(12.0),
                );
            }
            PaintTool::Selection => {
                let hk = self.app_settings.hotkeys.clone();
                let hint = format!(
                    "{} ({} / {} / {})",
                    strings.selection_hint,
                    hk.get(HotkeyAction::Copy).format(),
                    hk.get(HotkeyAction::Paste).format(),
                    hk.get(HotkeyAction::DeleteSelection).format(),
                );
                ui.label(egui::RichText::new(hint).color(theme.text_muted).size(12.0));
            }
        }

        ui.separator();

        if icon_button(
            ui,
            &theme,
            IconId::MirrorX,
            24.0,
            14.0,
            self.settings.mirror_x,
            true,
        )
        .on_hover_text(strings.mirror_x_tooltip)
        .clicked()
        {
            self.settings.mirror_x = !self.settings.mirror_x;
        }

        if icon_button(
            ui,
            &theme,
            IconId::Lock,
            24.0,
            14.0,
            self.settings.lock_face,
            true,
        )
        .on_hover_text(strings.uv_lock_tooltip)
        .clicked()
        {
            self.settings.lock_face = !self.settings.lock_face;
        }

        let ov_resp = ui.selectable_label(self.settings.overwrite_alpha, strings.overwrite_alpha);
        if ov_resp
            .on_hover_text(strings.overwrite_alpha_tooltip)
            .clicked()
        {
            self.settings.overwrite_alpha = !self.settings.overwrite_alpha;
        }
    }

    fn draw_left_panels(&mut self, ui: &mut egui::Ui) {
        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();
        let hk = self.app_settings.hotkeys.clone();

        // Узкая полоса инструментов (Material 3 Navigation Rail)
        egui::Panel::left("toolbox")
            .resizable(false)
            .exact_size(52.0)
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::symmetric(6, 10))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let tools = [
                        (
                            PaintTool::Brush,
                            IconId::Paintbrush,
                            HotkeyAction::ToolBrush,
                        ),
                        (PaintTool::Eraser, IconId::Eraser, HotkeyAction::ToolEraser),
                        (
                            PaintTool::Bucket,
                            IconId::PaintBucket,
                            HotkeyAction::ToolBucket,
                        ),
                        (PaintTool::Line, IconId::Line, HotkeyAction::ToolLine),
                        (
                            PaintTool::Rectangle,
                            IconId::Square,
                            HotkeyAction::ToolRectangle,
                        ),
                        (PaintTool::Shade, IconId::Shade, HotkeyAction::ToolShade),
                        (
                            PaintTool::Eyedropper,
                            IconId::Pipette,
                            HotkeyAction::ToolEyedropper,
                        ),
                        (
                            PaintTool::Selection,
                            IconId::Selection,
                            HotkeyAction::ToolSelection,
                        ),
                    ];
                    let active_tool = self.effective_tool(ui.ctx());
                    for (tool, icon, action) in tools {
                        let selected = active_tool == tool;
                        let tip = format!("{} ({})", tool.label(lang), hk.get(action).format());
                        if rail_icon_button(ui, &theme, icon, 38.0, 28.0, 16.0, selected)
                            .on_hover_text(&tip)
                            .clicked()
                        {
                            self.settings.tool = tool;
                        }
                    }
                });
            });

        // Outliner — части тела и 2-й слой
        egui::Panel::left("outliner")
            .resizable(true)
            .default_size(198.0)
            .min_size(164.0)
            .max_size(260.0)
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::same(10))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(strings.panel_body_parts)
                            .size(11.0)
                            .strong()
                            .color(theme.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let all_vis = self.visibility.iter().all(|v| *v);
                        if ui
                            .add_enabled(
                                !all_vis || self.isolated_box.is_some(),
                                egui::Button::new(egui::RichText::new(strings.btn_all).size(11.0)),
                            )
                            .on_hover_text(strings.btn_all_tooltip)
                            .clicked()
                        {
                            self.show_all_parts();
                        }

                        let ov_vis = self.any_overlay_visible();
                        if icon_button(ui, &theme, IconId::Layers, 20.0, 12.0, ov_vis, true)
                            .on_hover_text(strings.overlay_toggle_tooltip)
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
        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();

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
                theme.text_disabled
            } else if is_overlay {
                theme.overlay_label
            } else {
                theme.text_primary
            };

            let prefix = if is_overlay { "• " } else { "" };
            ui.label(
                egui::RichText::new(format!("{prefix}{}", box_id.label(lang)))
                    .size(12.5)
                    .color(label_color),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;

                let eye_icon = if visible { IconId::Eye } else { IconId::EyeOff };
                if inline_icon_button(
                    ui,
                    &theme,
                    eye_icon,
                    13.0,
                    visible,
                    theme.text_primary,
                    if visible {
                        strings.part_hide
                    } else {
                        strings.part_show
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
                    &theme,
                    IconId::Crosshair,
                    13.0,
                    isolated,
                    theme.accent,
                    strings.part_isolate,
                )
                .clicked()
                {
                    self.toggle_isolate(box_id);
                }
            });
        });
    }

    fn draw_right_panel(&mut self, ui: &mut egui::Ui) {
        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();
        let swap_hk = self
            .app_settings
            .hotkeys
            .get(HotkeyAction::SwapColors)
            .format();

        let show_uv_here = self.view_mode == WorkspaceView::Split;
        let default_w = if show_uv_here { 290.0 } else { 220.0 };

        egui::Panel::right("right_panel")
            .resizable(true)
            .default_size(default_w)
            .min_size(205.0)
            .max_size(460.0)
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::same(10))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(strings.panel_color_palette)
                        .size(11.0)
                        .strong()
                        .color(theme.text_muted),
                );
                ui.add_space(4.0);
                self.colors.ui(ui, &theme, lang, &swap_hk);

                if show_uv_here {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(strings.panel_uv_map)
                            .size(11.0)
                            .strong()
                            .color(theme.text_muted),
                    );
                    ui.add_space(3.0);
                    self.uv_editor.ui(
                        ui,
                        UvEditorFrame {
                            theme: &theme,
                            lang,
                            hotkeys: &self.app_settings.hotkeys,
                            canvas: &mut self.canvas,
                            settings: &self.settings,
                            colors: &mut self.colors,
                            hover_uv: &mut self.hover_uv,
                            visibility: &self.visibility,
                        },
                    );
                }
            });
    }

    fn draw_central_viewport(&mut self, ui: &mut egui::Ui) {
        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme.bg_viewport)
                    .inner_margin(Margin::same(0)),
            )
            .show(ui, |ui| {
                if self.view_mode == WorkspaceView::Only2d {
                    Frame::new()
                        .fill(theme.bg_viewport)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            self.uv_editor.ui(
                                ui,
                                UvEditorFrame {
                                    theme: &theme,
                                    lang,
                                    hotkeys: &self.app_settings.hotkeys,
                                    canvas: &mut self.canvas,
                                    settings: &self.settings,
                                    colors: &mut self.colors,
                                    hover_uv: &mut self.hover_uv,
                                    visibility: &self.visibility,
                                },
                            );
                        });
                    return;
                }

                // Верхняя мини-панель 3D-вьюпорта
                Frame::new()
                    .fill(theme.bg_panel)
                    .inner_margin(Margin::symmetric(8, 4))
                    .stroke(Stroke::new(1.0, theme.border))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            // Модель Classic / Slim
                            if ui
                                .selectable_label(
                                    self.canvas.model_type == SkinModelType::Classic,
                                    "Classic",
                                )
                                .on_hover_text(strings.classic_arms_tooltip)
                                .clicked()
                            {
                                self.canvas.model_type = SkinModelType::Classic;
                            }
                            if ui
                                .selectable_label(
                                    self.canvas.model_type == SkinModelType::Slim,
                                    "Slim",
                                )
                                .on_hover_text(strings.slim_arms_tooltip)
                                .clicked()
                            {
                                self.canvas.model_type = SkinModelType::Slim;
                            }

                            ui.separator();

                            // Поза
                            ui.add(IconId::Pose.image(14.0, theme.text_muted));
                            for pose in [SkinPose::Stand, SkinPose::Walk, SkinPose::TPose] {
                                if ui
                                    .selectable_label(self.pose == pose, pose.label(lang))
                                    .clicked()
                                {
                                    self.pose = pose;
                                }
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if icon_button(
                                    ui,
                                    &theme,
                                    IconId::ResetCamera,
                                    22.0,
                                    13.0,
                                    false,
                                    true,
                                )
                                .on_hover_text(strings.reset_camera_tooltip)
                                .clicked()
                                {
                                    self.camera.reset();
                                }
                                if icon_button(
                                    ui,
                                    &theme,
                                    IconId::Box3d,
                                    22.0,
                                    13.0,
                                    self.show_floor_grid,
                                    true,
                                )
                                .on_hover_text(strings.floor_grid_tooltip)
                                .clicked()
                                {
                                    self.show_floor_grid = !self.show_floor_grid;
                                }
                                if icon_button(
                                    ui,
                                    &theme,
                                    IconId::Grid,
                                    22.0,
                                    13.0,
                                    self.show_3d_pixel_grid,
                                    true,
                                )
                                .on_hover_text(strings.pixel_grid_3d_tooltip)
                                .clicked()
                                {
                                    self.show_3d_pixel_grid = !self.show_3d_pixel_grid;
                                }
                                let ov_vis = self.any_overlay_visible();
                                if icon_button(ui, &theme, IconId::Layers, 22.0, 13.0, ov_vis, true)
                                    .on_hover_text(strings.toggle_overlay_3d_tooltip)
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
                        bg_color: theme.bg_viewport,
                    };
                    let cb = gl_state.paint_callback(rect, params, pixels, self.canvas.version);
                    ui.painter_at(rect).add(cb);
                } else {
                    ui.painter().rect_filled(rect, 0.0, theme.bg_viewport);
                    let err_text = self
                        .gl_error
                        .as_deref()
                        .unwrap_or(strings.opengl_unavailable);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        err_text,
                        egui::FontId::proportional(13.0),
                        theme.danger,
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

        // Raycast под курсором: ластик, пипетка и тон/затемнение проходят сквозь прозрачный 2-й слой на нижний.
        // Исключение: если ластик зажали на непрозрачном 2-м слое, весь мазок остаётся на 2-м слое.
        let alt_held = ui.input(|i| i.modifiers.alt);
        if (alt_held || self.settings.tool == PaintTool::Eyedropper) && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        let locked_to_overlay =
            self.active_3d_stroke && self.stroke_3d_locked_layer == Some(SkinLayer::Overlay);
        let skip_transparent_overlay = !locked_to_overlay
            && (alt_held
                || matches!(
                    self.settings.tool,
                    PaintTool::Eyedropper | PaintTool::Eraser | PaintTool::Shade
                ));

        let pointer_pos = response.hover_pos().or_else(|| {
            if response.is_pointer_button_down_on() {
                ui.input(|i| i.pointer.interact_pos())
                    .filter(|pos| rect.contains(*pos))
            } else {
                None
            }
        });

        let hit = pointer_pos.and_then(|pos| {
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
        let primary_down =
            response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let primary_pressed = response.hovered() && ui.input(|i| i.pointer.primary_pressed());

        if primary_pressed
            && hit.is_none()
            && !self.active_3d_stroke
            && !alt_held
            && self.settings.tool != PaintTool::Selection
        {
            // Начало вращения ЛКМ по пустому пространству
            self.orbiting_3d_primary = true;
            self.stroke_3d_box_id = None;
        }
        if !primary_down {
            self.orbiting_3d_primary = false;
        }

        if self.orbiting_3d_primary && response.dragged_by(egui::PointerButton::Primary) {
            let delta = response.drag_delta();
            self.camera.yaw -= delta.x * 0.008;
            self.camera.pitch = (self.camera.pitch + delta.y * 0.008).clamp(-1.48, 1.48);
            return;
        }

        // Пипетка (или удержание Alt)
        if alt_held || self.settings.tool == PaintTool::Eyedropper {
            if self.active_3d_stroke {
                self.finish_3d_stroke();
            }
            if (primary_pressed || primary_down)
                && let Some(ref h) = hit
            {
                let c = self.canvas.pixel(h.u, h.v);
                if c[3] > 0 {
                    self.colors.set_primary_rgba(c);
                }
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
                        let msg = self.app_settings.language.strings().selection_works_on_2d;
                        self.status_message = Some((msg.into(), false));
                    }
                    PaintTool::Brush
                    | PaintTool::Eraser
                    | PaintTool::Shade
                    | PaintTool::Line
                    | PaintTool::Rectangle => {
                        self.active_3d_stroke = true;
                        self.stroke_3d_start_uv = Some((h.u, h.v));
                        self.stroke_3d_prev_uv = Some((h.u, h.v));
                        self.stroke_3d_prev_screen_pos = pointer_pos;
                        self.stroke_3d_locked_face =
                            find_face_at_uv(h.u, h.v, self.canvas.model_type);
                        self.stroke_3d_box_id = Some(h.box_id);
                        self.stroke_3d_locked_layer = if self.settings.tool == PaintTool::Eraser
                            && h.box_id.layer() == SkinLayer::Overlay
                        {
                            Some(SkinLayer::Overlay)
                        } else {
                            None
                        };
                        self.canvas.begin_stroke();
                        self.canvas
                            .set_stroke_locked_layer(self.stroke_3d_locked_layer);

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
            match self.settings.tool {
                PaintTool::Line => {
                    if let (Some(ref h), Some(start)) = (hit, self.stroke_3d_start_uv) {
                        let on_face = self
                            .stroke_3d_locked_face
                            .is_none_or(|f| f.contains(h.u, h.v));
                        if on_face {
                            self.canvas.preview_line(
                                start,
                                (h.u, h.v),
                                self.colors.primary,
                                &self.settings,
                                self.stroke_3d_locked_face,
                            );
                        }
                    }
                }
                PaintTool::Rectangle => {
                    if let (Some(ref h), Some(start)) = (hit, self.stroke_3d_start_uv) {
                        let on_face = self
                            .stroke_3d_locked_face
                            .is_none_or(|f| f.contains(h.u, h.v));
                        if on_face {
                            self.canvas.preview_rect(
                                start,
                                (h.u, h.v),
                                self.colors.primary,
                                &self.settings,
                                self.stroke_3d_locked_face,
                            );
                        }
                    }
                }
                PaintTool::Brush | PaintTool::Eraser | PaintTool::Shade => {
                    if let Some(cur_pos) = pointer_pos {
                        let prev_pos = self.stroke_3d_prev_screen_pos.unwrap_or(cur_pos);
                        let dist = prev_pos.distance(cur_pos);
                        let steps = ((dist / 2.0).ceil() as usize).clamp(1, 64);

                        for step in 1..=steps {
                            let sample_pos = if steps == 1 {
                                cur_pos
                            } else {
                                prev_pos.lerp(cur_pos, step as f32 / steps as f32)
                            };
                            let (origin, dir) = self.camera.screen_ray(sample_pos, rect);
                            let step_hit = raycast_skin(
                                origin,
                                dir,
                                self.canvas.model_type,
                                self.pose,
                                &self.visibility,
                                &self.canvas,
                                skip_transparent_overlay,
                            );

                            if let Some(h) = step_hit {
                                let layer_ok = self
                                    .stroke_3d_locked_layer
                                    .is_none_or(|layer| h.box_id.layer() == layer);
                                let face_ok = !self.settings.lock_face
                                    || self
                                        .stroke_3d_locked_face
                                        .is_none_or(|f| f.contains(h.u, h.v));
                                if layer_ok && face_ok {
                                    self.apply_3d_brush_hit(h.u, h.v);
                                } else {
                                    self.stroke_3d_prev_uv = None;
                                }
                            } else {
                                self.stroke_3d_prev_uv = None;
                            }
                        }

                        self.stroke_3d_prev_screen_pos = Some(cur_pos);
                    }
                }
                _ => {}
            }
        } else if !primary_down {
            self.finish_3d_stroke();
        }
    }

    fn finish_3d_stroke(&mut self) {
        if self.active_3d_stroke {
            self.canvas.end_stroke();
        }
        self.active_3d_stroke = false;
        self.stroke_3d_start_uv = None;
        self.stroke_3d_prev_uv = None;
        self.stroke_3d_prev_screen_pos = None;
        self.stroke_3d_locked_face = None;
        self.stroke_3d_box_id = None;
        self.stroke_3d_locked_layer = None;
    }

    fn apply_3d_brush_hit(&mut self, u: u32, v: u32) {
        let same_face = self
            .stroke_3d_prev_uv
            .and_then(|(pu, pv)| find_face_at_uv(pu, pv, self.canvas.model_type))
            .is_some_and(|f| f.contains(u, v));
        let prev = if same_face {
            self.stroke_3d_prev_uv
        } else {
            None
        };
        let face_lock = if self.settings.lock_face {
            self.stroke_3d_locked_face
        } else {
            find_face_at_uv(u, v, self.canvas.model_type)
        };
        self.canvas.apply_stroke_segment(
            prev,
            (u, v),
            self.colors.primary,
            &self.settings,
            face_lock,
        );
        self.stroke_3d_prev_uv = Some((u, v));
    }

    fn draw_status_bar(&mut self, ui: &mut egui::Ui) {
        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();

        egui::Panel::bottom("status_bar")
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::symmetric(12, 5))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let file_name = self
                        .current_file
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or(strings.new_skin_name);
                    let dirty_mark = if self.canvas.dirty { " *" } else { "" };
                    ui.label(
                        egui::RichText::new(format!("{file_name}{dirty_mark}"))
                            .size(11.5)
                            .color(theme.text_primary),
                    );

                    ui.separator();

                    ui.label(
                        egui::RichText::new(self.canvas.model_type.label())
                            .size(11.5)
                            .color(theme.text_muted),
                    );

                    if let Some((u, v)) = self.hover_uv {
                        ui.separator();
                        let part_str = if let Some((b_id, face)) = self.hover_box_info {
                            format!("{} • {} • ", b_id.label(lang), face.label(lang))
                        } else if let Some(rect) = find_face_at_uv(u, v, self.canvas.model_type) {
                            format!("{} • {} • ", rect.box_id.label(lang), rect.face.label(lang))
                        } else {
                            String::new()
                        };
                        ui.label(
                            egui::RichText::new(format!("{part_str}UV ({u}, {v})"))
                                .size(11.5)
                                .monospace()
                                .color(theme.text_muted),
                        );
                    }

                    if let Some((ref msg, is_err)) = self.status_message {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let col = if is_err { theme.danger } else { theme.accent };
                            ui.label(egui::RichText::new(msg).size(11.5).color(col));
                        });
                    }
                });
            });
    }

    fn draw_settings_modal(&mut self, ctx: &egui::Context) {
        let modal_t = ctx.animate_bool_with_time(
            egui::Id::new("settings_modal_anim"),
            self.settings_open,
            0.18,
        );
        if !self.settings_open {
            if modal_t > 0.01 {
                draw_modal_backdrop(
                    ctx,
                    self.blur_gl.as_ref(),
                    self.app_settings.enable_blur,
                    &self.app_settings.theme_colors,
                    modal_t,
                );
            }
            return;
        }

        // Захват клавиши, если включён режим переназначения хоткея
        if let Some(target_action) = self.listening_hotkey {
            let captured = ctx.input(capture_pressed_key);
            if let Some(hotkey) = captured {
                if hotkey.key == Key::Escape && !hotkey.ctrl && !hotkey.shift && !hotkey.alt {
                    self.listening_hotkey = None;
                } else {
                    self.hotkey_conflict = self
                        .app_settings
                        .hotkeys
                        .find_conflict(target_action, hotkey)
                        .map(|other| (target_action, other));
                    self.app_settings.hotkeys.set(target_action, hotkey);
                    self.app_settings.save();
                    self.listening_hotkey = None;
                }
            }
        }

        let theme = self.app_settings.theme_colors.clone();
        let lang = self.app_settings.language;
        let strings = lang.strings();
        let mut theme_dirty = false;
        let mut settings_changed = false;

        let modal = egui::Modal::new(egui::Id::new("settings_modal"))
            .backdrop_color(Color32::TRANSPARENT)
            .frame(
                Frame::new()
                    .fill(theme.surface_container)
                    .inner_margin(Margin::same(22))
                    .stroke(Stroke::new(1.0, theme.outline_variant))
                    .corner_radius(24.0),
            );

        draw_modal_backdrop(
            ctx,
            self.blur_gl.as_ref(),
            self.app_settings.enable_blur,
            &theme,
            modal_t,
        );

        let modal_resp = modal.show(ctx, |ui| {
            ui.set_min_width(520.0);
            ui.set_max_width(560.0);

            // Заголовок и вкладки
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(strings.settings_title)
                        .size(18.0)
                        .strong()
                        .color(theme.on_surface),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if m3_button(
                        ui,
                        &theme,
                        strings.btn_close,
                        M3ButtonKind::FilledTonal,
                        true,
                        0.0,
                    )
                    .clicked()
                    {
                        self.settings_open = false;
                        self.listening_hotkey = None;
                    }
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let tabs = [
                    (SettingsTab::General, strings.tab_general),
                    (SettingsTab::Appearance, strings.tab_appearance),
                    (SettingsTab::Hotkeys, strings.tab_hotkeys),
                ];
                for (idx, &(tab, label)) in tabs.iter().enumerate() {
                    if m3_segment_item(
                        ui,
                        &theme,
                        label,
                        self.settings_tab == tab,
                        SegmentPosition::from_index(idx, tabs.len()),
                        30.0,
                        92.0,
                    )
                    .clicked()
                    {
                        self.settings_tab = tab;
                        self.listening_hotkey = None;
                    }
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(8.0);

            match self.settings_tab {
                SettingsTab::General => {
                    ui.label(
                        egui::RichText::new(strings.language_label)
                            .size(13.5)
                            .strong()
                            .color(theme.on_surface),
                    );
                    ui.label(
                        egui::RichText::new(strings.language_hint)
                            .size(11.5)
                            .color(theme.on_surface_variant),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        let langs = [Language::En, Language::Ru];
                        for (idx, &candidate) in langs.iter().enumerate() {
                            if m3_segment_item(
                                ui,
                                &theme,
                                candidate.display_name(),
                                self.app_settings.language == candidate,
                                SegmentPosition::from_index(idx, langs.len()),
                                30.0,
                                100.0,
                            )
                            .clicked()
                            {
                                self.app_settings.language = candidate;
                                settings_changed = true;
                            }
                        }
                    });
                }
                SettingsTab::Appearance => {
                    ui.label(
                        egui::RichText::new(strings.theme_preset_label)
                            .size(13.5)
                            .strong()
                            .color(theme.on_surface),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        let presets = [
                            (ThemePreset::OledBlack, strings.preset_oled),
                            (ThemePreset::DarkSlate, strings.preset_dark_slate),
                            (ThemePreset::Light, strings.preset_light),
                            (ThemePreset::Custom, strings.preset_custom),
                        ];
                        for (idx, &(preset, label)) in presets.iter().enumerate() {
                            if m3_segment_item(
                                ui,
                                &theme,
                                label,
                                self.app_settings.theme_preset == preset,
                                SegmentPosition::from_index(idx, presets.len()),
                                28.0,
                                0.0,
                            )
                            .clicked()
                            {
                                self.app_settings.apply_preset(preset);
                                theme_dirty = true;
                                settings_changed = true;
                            }
                        }
                    });

                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(strings.accent_color_label)
                            .size(13.5)
                            .strong()
                            .color(theme.on_surface),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for &(preset_col, _name) in ACCENT_PRESETS {
                            let is_sel = self.app_settings.theme_colors.accent == preset_col;
                            let (rect, resp) =
                                ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::click());
                            ui.painter().circle_filled(rect.center(), 11.0, preset_col);
                            if is_sel {
                                ui.painter().circle_stroke(
                                    rect.center(),
                                    13.0,
                                    Stroke::new(2.0, theme.on_surface),
                                );
                            }
                            if resp.clicked() {
                                self.app_settings.set_accent(preset_col);
                                theme_dirty = true;
                                settings_changed = true;
                            }
                        }
                        ui.add_space(6.0);
                        let mut accent = self.app_settings.theme_colors.accent;
                        if ui.color_edit_button_srgba(&mut accent).changed() {
                            self.app_settings.set_accent(accent);
                            theme_dirty = true;
                            settings_changed = true;
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(strings.custom_colors_label)
                            .size(13.0)
                            .strong()
                            .color(theme.text_primary),
                    );
                    ui.add_space(4.0);

                    egui::Grid::new("custom_theme_colors_grid")
                        .num_columns(4)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            let colors = &mut self.app_settings.theme_colors;
                            let mut changed = false;

                            ui.label(strings.color_viewport_bg);
                            changed |= ui
                                .color_edit_button_srgba(&mut colors.bg_viewport)
                                .changed();
                            ui.label(strings.color_panel_bg);
                            changed |= ui.color_edit_button_srgba(&mut colors.bg_panel).changed();
                            ui.end_row();

                            ui.label(strings.color_surface_bg);
                            changed |= ui.color_edit_button_srgba(&mut colors.bg_surface).changed();
                            ui.label(strings.color_hover_bg);
                            changed |= ui.color_edit_button_srgba(&mut colors.bg_hover).changed();
                            ui.end_row();

                            ui.label(strings.color_border);
                            changed |= ui.color_edit_button_srgba(&mut colors.border).changed();
                            ui.label(strings.color_border_strong);
                            changed |= ui
                                .color_edit_button_srgba(&mut colors.border_strong)
                                .changed();
                            ui.end_row();

                            ui.label(strings.color_text_primary);
                            changed |= ui
                                .color_edit_button_srgba(&mut colors.text_primary)
                                .changed();
                            ui.label(strings.color_text_muted);
                            changed |= ui.color_edit_button_srgba(&mut colors.text_muted).changed();
                            ui.end_row();

                            if changed {
                                self.app_settings.theme_preset = ThemePreset::Custom;
                                self.app_settings.theme_colors.recompute_derived();
                                theme_dirty = true;
                                settings_changed = true;
                            }
                        });

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if m3_switch(
                            ui,
                            &theme,
                            &mut self.app_settings.enable_blur,
                            strings.blur_label,
                        )
                        .changed()
                        {
                            settings_changed = true;
                        }
                    });
                    ui.label(
                        egui::RichText::new(strings.blur_hint)
                            .size(11.5)
                            .color(theme.on_surface_variant),
                    );

                    ui.add_space(12.0);
                    if m3_button(
                        ui,
                        &theme,
                        strings.btn_reset_theme,
                        M3ButtonKind::Outlined,
                        true,
                        0.0,
                    )
                    .clicked()
                    {
                        self.app_settings.reset_theme();
                        theme_dirty = true;
                        settings_changed = true;
                    }
                }
                SettingsTab::Hotkeys => {
                    ui.label(
                        egui::RichText::new(strings.hotkeys_hint)
                            .size(11.5)
                            .color(theme.text_muted),
                    );
                    if let Some((a, b)) = self.hotkey_conflict {
                        ui.add_space(4.0);
                        let msg = format!(
                            "{}{} ↔ {}",
                            strings.hotkey_conflict_prefix,
                            a.label(lang),
                            b.label(lang)
                        );
                        ui.label(egui::RichText::new(msg).size(11.5).color(theme.danger));
                    }
                    ui.add_space(6.0);

                    egui::ScrollArea::vertical()
                        .max_height(260.0)
                        .show(ui, |ui| {
                            for &action in HotkeyAction::ALL {
                                let is_listening = self.listening_hotkey == Some(action);
                                let hk_text = if is_listening {
                                    strings.hotkey_listening.to_owned()
                                } else {
                                    self.app_settings.hotkeys.get(action).format()
                                };

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(action.label(lang))
                                            .size(12.5)
                                            .color(theme.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let btn_text = if is_listening {
                                            egui::RichText::new(hk_text)
                                                .color(theme.accent)
                                                .monospace()
                                                .strong()
                                        } else {
                                            egui::RichText::new(hk_text).monospace()
                                        };
                                        if ui
                                            .add_sized([120.0, 22.0], egui::Button::new(btn_text))
                                            .clicked()
                                        {
                                            self.listening_hotkey =
                                                if is_listening { None } else { Some(action) };
                                        }
                                    });
                                });
                            }
                        });

                    ui.add_space(8.0);
                    if ui.button(strings.btn_reset_hotkeys).clicked() {
                        self.app_settings.hotkeys.reset_defaults();
                        self.hotkey_conflict = None;
                        self.listening_hotkey = None;
                        settings_changed = true;
                    }
                }
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(env!("CARGO_PKG_VERSION"))
                        .size(11.5)
                        .color(theme.on_surface_variant),
                );
            });
        });

        if theme_dirty {
            apply_theme(ctx, &self.app_settings.theme_colors);
        }
        if settings_changed {
            self.app_settings.save();
        }
        if modal_resp.should_close() && self.listening_hotkey.is_none() {
            self.settings_open = false;
        }
    }

    fn create_skin_from_menu(&mut self, blank: bool) {
        let strings = self.app_settings.language.strings();
        self.canvas = SkinCanvas::new_mannequin(self.menu_model_type);
        if blank {
            self.canvas.reset_to_blank();
        }
        self.current_file = None;
        self.has_active_document = true;
        self.in_main_menu = false;
        self.camera.reset();
        let msg = if blank {
            strings.created_blank_skin
        } else {
            strings.created_new_mannequin
        };
        self.status_message = Some((msg.into(), false));
    }

    fn open_recent_file(&mut self, path: &Path) {
        let lang = self.app_settings.language;
        let strings = lang.strings();
        match self.canvas.load_from_png(path, lang) {
            Ok(upgraded) => {
                self.app_settings.push_recent_file(path);
                self.app_settings.save();
                self.recent_previews.remove(path);
                self.current_file = Some(path.to_path_buf());
                self.has_active_document = true;
                self.in_main_menu = false;
                let msg = if upgraded {
                    strings.loaded_64x32
                } else {
                    strings.skin_loaded
                };
                self.status_message = Some((msg.into(), false));
            }
            Err(err) => {
                self.status_message = Some((err, true));
            }
        }
    }

    fn load_recent_preview(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) -> Option<egui::TextureHandle> {
        if let Some(cached) = self.recent_previews.get(path) {
            return cached.clone();
        }
        let handle = std::fs::read(path)
            .ok()
            .and_then(|bytes| image::load_from_memory(&bytes).ok())
            .map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                ctx.load_texture(
                    format!("recent_preview:{}", path.display()),
                    color_image,
                    egui::TextureOptions::NEAREST,
                )
            });
        self.recent_previews
            .insert(path.to_path_buf(), handle.clone());
        handle
    }

    fn draw_main_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.app_settings.theme_colors.clone();
        let strings = self.app_settings.language.strings();

        // Верхняя полоса главного меню (M3 Top App Bar)
        egui::Panel::top("main_menu_top_bar")
            .frame(
                Frame::new()
                    .fill(theme.surface_container_low)
                    .inner_margin(Margin::symmetric(20, 12))
                    .stroke(Stroke::new(1.0, theme.outline_variant)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(IconId::Box3d.image(22.0, theme.primary));
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("SkinBench")
                            .size(18.0)
                            .strong()
                            .color(theme.on_surface),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(strings.menu_subtitle)
                            .size(12.5)
                            .color(theme.on_surface_variant),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if icon_button(
                            ui,
                            &theme,
                            IconId::Settings,
                            32.0,
                            17.0,
                            self.settings_open,
                            true,
                        )
                        .on_hover_text(strings.settings_tooltip)
                        .clicked()
                        {
                            self.settings_open = true;
                        }

                        if self.has_active_document
                            && m3_button(
                                ui,
                                &theme,
                                strings.menu_back_to_editor,
                                M3ButtonKind::FilledTonal,
                                true,
                                0.0,
                            )
                            .clicked()
                        {
                            self.in_main_menu = false;
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme.bg_viewport)
                    .inner_margin(Margin::same(24)),
            )
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                let content_w = avail_w.min(640.0);
                let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(side_pad);
                            ui.vertical(|ui| {
                                ui.set_width(content_w);

                                // Карточка «Создать скин»
                                m3_card_frame(&theme).show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(strings.menu_new_skin)
                                            .size(16.0)
                                            .strong()
                                            .color(theme.text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(strings.menu_model_format)
                                            .size(12.0)
                                            .color(theme.text_muted),
                                    );
                                    ui.add_space(10.0);

                                    // Выбор Classic / Slim
                                    let card_gap = 10.0;
                                    let card_w = ((content_w - 36.0 - card_gap) * 0.5).max(120.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = card_gap;
                                        for (model, title, desc, arm_px) in [
                                            (
                                                SkinModelType::Classic,
                                                strings.menu_classic_title,
                                                strings.menu_classic_desc,
                                                4.0_f32,
                                            ),
                                            (
                                                SkinModelType::Slim,
                                                strings.menu_slim_title,
                                                strings.menu_slim_desc,
                                                3.0_f32,
                                            ),
                                        ] {
                                            let selected = self.menu_model_type == model;
                                            let (rect, resp) = ui.allocate_exact_size(
                                                egui::vec2(card_w, 64.0),
                                                Sense::click(),
                                            );
                                            let hover_t = ctx.animate_bool_with_time(
                                                resp.id.with("hover"),
                                                resp.hovered(),
                                                0.14,
                                            );
                                            let active_t = ctx.animate_bool_with_time(
                                                resp.id.with("active"),
                                                selected,
                                                0.16,
                                            );
                                            let press_t = ctx.animate_bool_with_time(
                                                resp.id.with("press"),
                                                resp.is_pointer_button_down_on(),
                                                0.08,
                                            );

                                            let bg = blend_color(
                                                blend_color(
                                                    theme.surface_container_high,
                                                    theme.bg_hover,
                                                    hover_t,
                                                ),
                                                theme.secondary_container,
                                                active_t,
                                            );
                                            let draw_rect = rect.shrink(press_t * 1.0);
                                            ui.painter().rect_filled(draw_rect, 14.0, bg);
                                            if selected {
                                                ui.painter().rect_stroke(
                                                    draw_rect,
                                                    14.0,
                                                    Stroke::new(1.5, theme.primary),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }

                                            // Мини-силуэт руки 4px vs 3px
                                            let arm_w = arm_px * 3.5;
                                            let arm_rect = Rect::from_center_size(
                                                egui::pos2(
                                                    draw_rect.left() + 24.0,
                                                    draw_rect.center().y,
                                                ),
                                                egui::vec2(arm_w, 30.0),
                                            );
                                            let arm_color = blend_color(
                                                theme.on_surface_variant,
                                                theme.on_secondary_container,
                                                active_t,
                                            );
                                            ui.painter().rect_filled(arm_rect, 4.0, arm_color);

                                            let text_left = draw_rect.left() + 46.0;
                                            ui.painter().text(
                                                egui::pos2(text_left, draw_rect.center().y - 9.0),
                                                egui::Align2::LEFT_CENTER,
                                                title,
                                                egui::FontId::proportional(14.0),
                                                theme.text_primary,
                                            );
                                            ui.painter().text(
                                                egui::pos2(text_left, draw_rect.center().y + 9.0),
                                                egui::Align2::LEFT_CENTER,
                                                desc,
                                                egui::FontId::proportional(11.5),
                                                theme.text_muted,
                                            );

                                            if resp.clicked() {
                                                self.menu_model_type = model;
                                            }
                                        }
                                    });

                                    ui.add_space(14.0);

                                    // Кнопки создания и открытия
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let create_resp = animated_action_button(
                                            ui,
                                            &theme,
                                            strings.menu_create_mannequin,
                                            true,
                                        );
                                        if create_resp.clicked() {
                                            self.create_skin_from_menu(false);
                                        }

                                        if animated_action_button(
                                            ui,
                                            &theme,
                                            strings.menu_create_blank,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            self.create_skin_from_menu(true);
                                        }

                                        if animated_action_button(
                                            ui,
                                            &theme,
                                            strings.menu_open_file,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            self.start_open_dialog(ctx);
                                        }
                                    });
                                });

                                ui.add_space(16.0);

                                // Карточка «Последние файлы»
                                m3_card_frame(&theme).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(strings.menu_recent_files)
                                                .size(15.0)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if !self.app_settings.recent_files.is_empty()
                                                    && animated_pill(
                                                        ui,
                                                        &theme,
                                                        strings.menu_clear_recent,
                                                        false,
                                                        0.0,
                                                    )
                                                    .clicked()
                                                {
                                                    self.app_settings.clear_recent_files();
                                                    self.app_settings.save();
                                                    self.recent_previews.clear();
                                                }
                                            },
                                        );
                                    });

                                    ui.add_space(10.0);

                                    if self.app_settings.recent_files.is_empty() {
                                        ui.label(
                                            egui::RichText::new(strings.menu_recent_empty)
                                                .size(12.5)
                                                .color(theme.text_muted),
                                        );
                                    } else {
                                        let entries = self.app_settings.recent_files.clone();
                                        let mut clicked_path: Option<PathBuf> = None;

                                        for entry in &entries {
                                            let exists = entry.path.exists();
                                            let preview = if exists {
                                                self.load_recent_preview(ctx, &entry.path)
                                            } else {
                                                None
                                            };

                                            let row_w = content_w - 36.0;
                                            let (rect, resp) = ui.allocate_exact_size(
                                                egui::vec2(row_w, 46.0),
                                                if exists {
                                                    Sense::click()
                                                } else {
                                                    Sense::hover()
                                                },
                                            );
                                            let hover_t = ctx.animate_bool_with_time(
                                                resp.id.with("hover"),
                                                resp.hovered() && exists,
                                                0.14,
                                            );
                                            let press_t = ctx.animate_bool_with_time(
                                                resp.id.with("press"),
                                                resp.is_pointer_button_down_on() && exists,
                                                0.08,
                                            );

                                            let row_bg = blend_color(
                                                theme.surface_container_high,
                                                theme.bg_hover,
                                                hover_t,
                                            );
                                            let draw_rect = rect.shrink(press_t * 0.8);
                                            ui.painter().rect_filled(draw_rect, 12.0, row_bg);

                                            let thumb_rect = Rect::from_min_size(
                                                egui::pos2(
                                                    draw_rect.left() + 9.0,
                                                    draw_rect.center().y - 14.0,
                                                ),
                                                egui::vec2(28.0, 28.0),
                                            );
                                            ui.painter().rect_filled(
                                                thumb_rect,
                                                8.0,
                                                theme.surface,
                                            );
                                            if let Some(tex) = preview {
                                                ui.painter().image(
                                                    tex.id(),
                                                    thumb_rect,
                                                    Rect::from_min_max(
                                                        egui::pos2(0.0, 0.0),
                                                        egui::pos2(1.0, 1.0),
                                                    ),
                                                    Color32::WHITE,
                                                );
                                            } else {
                                                IconId::FilePlus
                                                    .image(15.0, theme.text_disabled)
                                                    .paint_at(ui, thumb_rect.shrink(6.0));
                                            }

                                            let file_name = entry
                                                .path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("skin.png");
                                            let dir_str = entry
                                                .path
                                                .parent()
                                                .map(|p| p.to_string_lossy().into_owned())
                                                .unwrap_or_default();

                                            let text_x = thumb_rect.right() + 10.0;
                                            ui.painter().text(
                                                egui::pos2(text_x, draw_rect.center().y - 8.0),
                                                egui::Align2::LEFT_CENTER,
                                                file_name,
                                                egui::FontId::proportional(13.0),
                                                if exists {
                                                    theme.text_primary
                                                } else {
                                                    theme.text_disabled
                                                },
                                            );
                                            ui.painter().text(
                                                egui::pos2(text_x, draw_rect.center().y + 8.0),
                                                egui::Align2::LEFT_CENTER,
                                                &dir_str,
                                                egui::FontId::proportional(11.0),
                                                theme.text_muted,
                                            );

                                            let right_label = if exists {
                                                format_unix_timestamp(entry.modified_unix)
                                            } else {
                                                strings.menu_file_missing.to_owned()
                                            };
                                            let right_color = if exists {
                                                theme.text_muted
                                            } else {
                                                theme.danger
                                            };
                                            ui.painter().text(
                                                egui::pos2(
                                                    draw_rect.right() - 10.0,
                                                    draw_rect.center().y,
                                                ),
                                                egui::Align2::RIGHT_CENTER,
                                                right_label,
                                                egui::FontId::proportional(11.0),
                                                right_color,
                                            );

                                            if resp.clicked() && exists {
                                                clicked_path = Some(entry.path.clone());
                                            }
                                            ui.add_space(6.0);
                                        }

                                        if let Some(path) = clicked_path {
                                            self.open_recent_file(&path);
                                        }
                                    }
                                });
                            });
                        });
                    });
            });
    }
}

fn draw_modal_backdrop(
    ctx: &egui::Context,
    blur_gl: Option<&BackdropBlurState>,
    enable_blur: bool,
    theme: &ThemeColors,
    opacity: f32,
) {
    let clamped = opacity.clamp(0.0, 1.0);
    if clamped <= 0.01 {
        return;
    }

    let screen_rect = ctx.content_rect();
    let layer_id = egui::LayerId::new(egui::Order::Middle, egui::Id::new("modal_blur_backdrop"));
    let painter = ctx.layer_painter(layer_id);

    let tint = if theme.is_dark() {
        Color32::from_rgba_unmultiplied(0, 0, 0, (115.0 * clamped).round() as u8)
    } else {
        Color32::from_rgba_unmultiplied(20, 24, 30, (80.0 * clamped).round() as u8)
    };

    if enable_blur && let Some(blur) = blur_gl {
        let shader_tint = if theme.is_dark() {
            Color32::from_rgba_unmultiplied(0, 0, 0, 105)
        } else {
            Color32::from_rgba_unmultiplied(24, 28, 36, 70)
        };
        painter.add(blur.paint_callback(screen_rect, 2.6, shader_tint, clamped));
        return;
    }

    painter.rect_filled(screen_rect, 0.0, tint);
}

fn animated_pill(
    ui: &mut egui::Ui,
    theme: &ThemeColors,
    label: &str,
    selected: bool,
    min_width: f32,
) -> egui::Response {
    let font = egui::FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme.on_surface);
    let desired = egui::vec2((galley.size().x + 22.0).max(min_width), 28.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx();
        let hover_t = ctx.animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.14);
        let active_t = ctx.animate_bool_with_time(resp.id.with("active"), selected, 0.16);
        let press_t = ctx.animate_bool_with_time(
            resp.id.with("press"),
            resp.is_pointer_button_down_on(),
            0.08,
        );

        let bg = blend_color(
            blend_color(theme.surface_container_high, theme.bg_hover, hover_t),
            theme.secondary_container,
            active_t,
        );
        let text_col = blend_color(
            theme.on_surface_variant,
            theme.on_secondary_container,
            (hover_t * 0.6 + active_t).min(1.0),
        );
        let draw_rect = rect.shrink(press_t * 0.6);

        ui.painter()
            .rect_filled(draw_rect, draw_rect.height() * 0.5, bg);
        ui.painter().text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.5),
            text_col,
        );
    }

    resp
}

fn animated_action_button(
    ui: &mut egui::Ui,
    theme: &ThemeColors,
    label: &str,
    primary: bool,
) -> egui::Response {
    let kind = if primary {
        M3ButtonKind::Filled
    } else {
        M3ButtonKind::FilledTonal
    };
    m3_button(ui, theme, label, kind, true, 0.0)
}

fn format_unix_timestamp(ts: u64) -> String {
    if ts == 0 {
        return String::new();
    }
    let days = (ts / 86_400) as i64;
    let secs_of_day = ts % 86_400;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;

    // Howard Hinnant's civil_from_days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);

    format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}

impl eframe::App for SkinBenchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_file_dialog(&ctx);
        self.handle_close_request(&ctx);
        if !self.in_main_menu {
            self.handle_shortcuts(&ctx);
        }

        let menu_t = ctx.animate_bool_with_time(
            egui::Id::new("screen_main_menu_anim"),
            self.in_main_menu,
            0.22,
        );

        if self.in_main_menu {
            self.draw_main_menu(ui, &ctx);
        } else {
            self.draw_top_bar(ui);
            self.draw_status_bar(ui);
            self.draw_left_panels(ui);
            self.draw_right_panel(ui);
            self.draw_central_viewport(ui);
        }

        // Плавный переход между главным меню и редактором
        if menu_t > 0.01 && menu_t < 0.99 {
            let fade_alpha = (1.0 - (menu_t * 2.0 - 1.0).abs()).clamp(0.0, 1.0) * 0.45;
            let bg = self.app_settings.theme_colors.bg_viewport;
            let overlay = Color32::from_rgba_unmultiplied(
                bg.r(),
                bg.g(),
                bg.b(),
                (fade_alpha * 255.0).round() as u8,
            );
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new("screen_transition_fade"),
            ));
            painter.rect_filled(ctx.content_rect(), 0.0, overlay);
        }

        self.draw_unsaved_modal(&ctx);
        self.draw_settings_modal(&ctx);
        self.sync_window_title(&ctx);

        let _ = Pos2::ZERO;
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if let Some(gl) = gl {
            if let Some(state) = self.viewport_gl.as_ref() {
                state.destroy(gl);
            }
            if let Some(blur) = self.blur_gl.as_ref() {
                blur.destroy(gl);
            }
        }
    }
}
