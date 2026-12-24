use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use egui::{Color32, InputState, Key};

use crate::i18n::Language;
use crate::theme::{ThemeColors, ThemePreset, DEFAULT_ACCENT};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hotkey {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: Key,
}

impl Hotkey {
    pub const fn new(key: Key) -> Self {
        Self {
            ctrl: false,
            shift: false,
            alt: false,
            key,
        }
    }

    pub const fn ctrl(key: Key) -> Self {
        Self {
            ctrl: true,
            shift: false,
            alt: false,
            key,
        }
    }

    pub const fn ctrl_shift(key: Key) -> Self {
        Self {
            ctrl: true,
            shift: true,
            alt: false,
            key,
        }
    }

    pub fn matches_pressed(self, input: &InputState) -> bool {
        let ctrl_held = input.modifiers.ctrl || input.modifiers.command;
        ctrl_held == self.ctrl
            && input.modifiers.shift == self.shift
            && input.modifiers.alt == self.alt
            && input.key_pressed(self.key)
    }

    pub fn format(self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.alt {
            parts.push("Alt");
        }
        parts.push(key_to_label(self.key));
        parts.join("+")
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let tokens: Vec<&str> = trimmed.split('+').map(str::trim).collect();
        if tokens.is_empty() {
            return None;
        }

        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut key_opt = None;

        for (idx, token) in tokens.iter().enumerate() {
            let is_last = idx + 1 == tokens.len();
            if !is_last {
                match token.to_ascii_lowercase().as_str() {
                    "ctrl" | "control" | "cmd" => ctrl = true,
                    "shift" => shift = true,
                    "alt" => alt = true,
                    _ => return None,
                }
            } else {
                key_opt = label_to_key(token);
            }
        }

        key_opt.map(|key| Self {
            ctrl,
            shift,
            alt,
            key,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HotkeyAction {
    ToolBrush,
    ToolEraser,
    ToolBucket,
    ToolLine,
    ToolRectangle,
    ToolShade,
    ToolEyedropper,
    ToolSelection,
    Undo,
    Redo,
    Copy,
    Paste,
    DeleteSelection,
    ClearSelection,
    SwapColors,
    BrushSizeDown,
    BrushSizeUp,
    OpenFile,
    SaveFile,
    SaveAs,
    OpenSettings,
}

impl HotkeyAction {
    pub const ALL: &'static [Self] = &[
        Self::ToolBrush,
        Self::ToolEraser,
        Self::ToolBucket,
        Self::ToolLine,
        Self::ToolRectangle,
        Self::ToolShade,
        Self::ToolEyedropper,
        Self::ToolSelection,
        Self::Undo,
        Self::Redo,
        Self::Copy,
        Self::Paste,
        Self::DeleteSelection,
        Self::ClearSelection,
        Self::SwapColors,
        Self::BrushSizeDown,
        Self::BrushSizeUp,
        Self::OpenFile,
        Self::SaveFile,
        Self::SaveAs,
        Self::OpenSettings,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::ToolBrush => "tool_brush",
            Self::ToolEraser => "tool_eraser",
            Self::ToolBucket => "tool_bucket",
            Self::ToolLine => "tool_line",
            Self::ToolRectangle => "tool_rectangle",
            Self::ToolShade => "tool_shade",
            Self::ToolEyedropper => "tool_eyedropper",
            Self::ToolSelection => "tool_selection",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::DeleteSelection => "delete_selection",
            Self::ClearSelection => "clear_selection",
            Self::SwapColors => "swap_colors",
            Self::BrushSizeDown => "brush_size_down",
            Self::BrushSizeUp => "brush_size_up",
            Self::OpenFile => "open_file",
            Self::SaveFile => "save_file",
            Self::SaveAs => "save_as",
            Self::OpenSettings => "open_settings",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|a| a.id() == id.trim())
    }

    pub fn default_hotkey(self) -> Hotkey {
        match self {
            Self::ToolBrush => Hotkey::new(Key::B),
            Self::ToolEraser => Hotkey::new(Key::E),
            Self::ToolBucket => Hotkey::new(Key::F),
            Self::ToolLine => Hotkey::new(Key::L),
            Self::ToolRectangle => Hotkey::new(Key::U),
            Self::ToolShade => Hotkey::new(Key::D),
            Self::ToolEyedropper => Hotkey::new(Key::I),
            Self::ToolSelection => Hotkey::new(Key::M),
            Self::Undo => Hotkey::ctrl(Key::Z),
            Self::Redo => Hotkey::ctrl(Key::Y),
            Self::Copy => Hotkey::ctrl(Key::C),
            Self::Paste => Hotkey::ctrl(Key::V),
            Self::DeleteSelection => Hotkey::new(Key::Delete),
            Self::ClearSelection => Hotkey::new(Key::Escape),
            Self::SwapColors => Hotkey::new(Key::X),
            Self::BrushSizeDown => Hotkey::new(Key::OpenBracket),
            Self::BrushSizeUp => Hotkey::new(Key::CloseBracket),
            Self::OpenFile => Hotkey::ctrl(Key::O),
            Self::SaveFile => Hotkey::ctrl(Key::S),
            Self::SaveAs => Hotkey::ctrl_shift(Key::S),
            Self::OpenSettings => Hotkey::ctrl(Key::Comma),
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match lang {
            Language::En => match self {
                Self::ToolBrush => "Tool: Brush",
                Self::ToolEraser => "Tool: Eraser",
                Self::ToolBucket => "Tool: Fill Bucket",
                Self::ToolLine => "Tool: Line",
                Self::ToolRectangle => "Tool: Rectangle",
                Self::ToolShade => "Tool: Shade / Noise",
                Self::ToolEyedropper => "Tool: Eyedropper",
                Self::ToolSelection => "Tool: Selection",
                Self::Undo => "Undo",
                Self::Redo => "Redo",
                Self::Copy => "Copy selection",
                Self::Paste => "Paste selection",
                Self::DeleteSelection => "Delete selection",
                Self::ClearSelection => "Deselect",
                Self::SwapColors => "Swap primary/secondary colors",
                Self::BrushSizeDown => "Decrease brush size",
                Self::BrushSizeUp => "Increase brush size",
                Self::OpenFile => "Open PNG",
                Self::SaveFile => "Save PNG",
                Self::SaveAs => "Save PNG as...",
                Self::OpenSettings => "Open Settings",
            },
            Language::Ru => match self {
                Self::ToolBrush => "Инструмент: Кисть",
                Self::ToolEraser => "Инструмент: Ластик",
                Self::ToolBucket => "Инструмент: Заливка",
                Self::ToolLine => "Инструмент: Линия",
                Self::ToolRectangle => "Инструмент: Прямоугольник",
                Self::ToolShade => "Инструмент: Тон / Шум",
                Self::ToolEyedropper => "Инструмент: Пипетка",
                Self::ToolSelection => "Инструмент: Выделение",
                Self::Undo => "Отменить",
                Self::Redo => "Повторить",
                Self::Copy => "Копировать выделение",
                Self::Paste => "Вставить выделение",
                Self::DeleteSelection => "Очистить выделение",
                Self::ClearSelection => "Снять выделение",
                Self::SwapColors => "Поменять цвета местами",
                Self::BrushSizeDown => "Уменьшить размер кисти",
                Self::BrushSizeUp => "Увеличить размер кисти",
                Self::OpenFile => "Открыть PNG",
                Self::SaveFile => "Сохранить PNG",
                Self::SaveAs => "Сохранить PNG как...",
                Self::OpenSettings => "Открыть настройки",
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeyMap {
    entries: Vec<(HotkeyAction, Hotkey)>,
}

impl Default for HotkeyMap {
    fn default() -> Self {
        let entries = HotkeyAction::ALL
            .iter()
            .copied()
            .map(|action| (action, action.default_hotkey()))
            .collect();
        Self { entries }
    }
}

impl HotkeyMap {
    pub fn get(&self, action: HotkeyAction) -> Hotkey {
        self.entries
            .iter()
            .find(|(a, _)| *a == action)
            .map(|(_, k)| *k)
            .unwrap_or_else(|| action.default_hotkey())
    }

    pub fn set(&mut self, action: HotkeyAction, hotkey: Hotkey) {
        if let Some((_, existing)) = self.entries.iter_mut().find(|(a, _)| *a == action) {
            *existing = hotkey;
        }
    }

    pub fn find_conflict(&self, action: HotkeyAction, hotkey: Hotkey) -> Option<HotkeyAction> {
        self.entries
            .iter()
            .find(|(a, k)| *a != action && *k == hotkey)
            .map(|(a, _)| *a)
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }

    pub fn iter(&self) -> impl Iterator<Item = &(HotkeyAction, Hotkey)> {
        self.entries.iter()
    }
}

const MAX_RECENT_FILES: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentFileEntry {
    pub path: PathBuf,
    pub modified_unix: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppSettings {
    pub language: Language,
    pub theme_preset: ThemePreset,
    pub theme_colors: ThemeColors,
    pub hotkeys: HotkeyMap,
    pub enable_blur: bool,
    pub recent_files: Vec<RecentFileEntry>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::En,
            theme_preset: ThemePreset::OledBlack,
            theme_colors: ThemeColors::from_preset(ThemePreset::OledBlack, DEFAULT_ACCENT),
            hotkeys: HotkeyMap::default(),
            enable_blur: true,
            recent_files: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn apply_preset(&mut self, preset: ThemePreset) {
        self.theme_preset = preset;
        let accent = self.theme_colors.accent;
        self.theme_colors = ThemeColors::from_preset(preset, accent);
    }

    pub fn set_accent(&mut self, accent: Color32) {
        self.theme_colors.set_accent(accent);
    }

    pub fn reset_theme(&mut self) {
        self.theme_preset = ThemePreset::OledBlack;
        self.theme_colors = ThemeColors::from_preset(ThemePreset::OledBlack, DEFAULT_ACCENT);
    }

    pub fn push_recent_file(&mut self, path: &Path) {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let modified_unix = fs::metadata(&canonical)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|dur| dur.as_secs())
            .unwrap_or(0);

        self.recent_files.retain(|entry| entry.path != canonical);
        self.recent_files.insert(
            0,
            RecentFileEntry {
                path: canonical,
                modified_unix,
            },
        );
        if self.recent_files.len() > MAX_RECENT_FILES {
            self.recent_files.truncate(MAX_RECENT_FILES);
        }
    }

    pub fn clear_recent_files(&mut self) {
        self.recent_files.clear();
    }

    pub fn load_or_default() -> Self {
        let mut settings = Self::default();
        let Some(path) = config_file_path() else {
            return settings;
        };
        let Ok(content) = fs::read_to_string(&path) else {
            return settings;
        };

        let mut loaded_preset = ThemePreset::OledBlack;
        let mut loaded_accent = DEFAULT_ACCENT;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, val)) = trimmed.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();

            match key {
                "language" => {
                    if let Some(lang) = Language::from_code(val) {
                        settings.language = lang;
                    }
                }
                "enable_blur" => {
                    match val.to_ascii_lowercase().as_str() {
                        "true" | "1" | "yes" => settings.enable_blur = true,
                        "false" | "0" | "no" => settings.enable_blur = false,
                        _ => {}
                    }
                }
                "recent" => {
                    if let Some((ts_str, raw_path)) = val.split_once('|') {
                        let modified_unix = ts_str.trim().parse::<u64>().unwrap_or(0);
                        let trimmed_path = raw_path.trim();
                        if !trimmed_path.is_empty() && settings.recent_files.len() < MAX_RECENT_FILES {
                            let path = PathBuf::from(trimmed_path);
                            if !settings.recent_files.iter().any(|e| e.path == path) {
                                settings.recent_files.push(RecentFileEntry {
                                    path,
                                    modified_unix,
                                });
                            }
                        }
                    }
                }
                "theme_preset" => {
                    if let Some(preset) = ThemePreset::from_id(val) {
                        loaded_preset = preset;
                        settings.theme_preset = preset;
                        settings.theme_colors = ThemeColors::from_preset(preset, loaded_accent);
                    }
                }
                "accent" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        loaded_accent = col;
                        settings.theme_colors.set_accent(col);
                    }
                }
                "color_bg_viewport" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.bg_viewport = col;
                    }
                }
                "color_bg_panel" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.bg_panel = col;
                    }
                }
                "color_bg_surface" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.bg_surface = col;
                    }
                }
                "color_bg_hover" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.bg_hover = col;
                    }
                }
                "color_border" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.border = col;
                    }
                }
                "color_border_strong" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.border_strong = col;
                    }
                }
                "color_text_primary" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.text_primary = col;
                    }
                }
                "color_text_muted" => {
                    if let Some(col) = parse_hex_rgb(val) {
                        settings.theme_colors.text_muted = col;
                    }
                }
                _ if key.starts_with("hotkey.") => {
                    let action_id = &key["hotkey.".len()..];
                    if let (Some(action), Some(hk)) =
                        (HotkeyAction::from_id(action_id), Hotkey::parse(val))
                    {
                        settings.hotkeys.set(action, hk);
                    }
                }
                _ => {}
            }
        }

        if loaded_preset != ThemePreset::Custom {
            settings.theme_colors = ThemeColors::from_preset(loaded_preset, loaded_accent);
        } else {
            settings.theme_colors.set_accent(loaded_accent);
        }

        settings
    }

    pub fn save(&self) {
        let Some(path) = config_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            if fs::create_dir_all(parent).is_err() {
                return;
            }
        }

        let mut lines = Vec::new();
        lines.push("# SkinBench configuration".to_owned());
        lines.push(format!("language={}", self.language.code()));
        lines.push(format!("enable_blur={}", self.enable_blur));
        lines.push(format!("theme_preset={}", self.theme_preset.id()));
        lines.push(format!("accent={}", format_hex_rgb(self.theme_colors.accent)));
        lines.push(format!(
            "color_bg_viewport={}",
            format_hex_rgb(self.theme_colors.bg_viewport)
        ));
        lines.push(format!(
            "color_bg_panel={}",
            format_hex_rgb(self.theme_colors.bg_panel)
        ));
        lines.push(format!(
            "color_bg_surface={}",
            format_hex_rgb(self.theme_colors.bg_surface)
        ));
        lines.push(format!(
            "color_bg_hover={}",
            format_hex_rgb(self.theme_colors.bg_hover)
        ));
        lines.push(format!(
            "color_border={}",
            format_hex_rgb(self.theme_colors.border)
        ));
        lines.push(format!(
            "color_border_strong={}",
            format_hex_rgb(self.theme_colors.border_strong)
        ));
        lines.push(format!(
            "color_text_primary={}",
            format_hex_rgb(self.theme_colors.text_primary)
        ));
        lines.push(format!(
            "color_text_muted={}",
            format_hex_rgb(self.theme_colors.text_muted)
        ));

        for (action, hotkey) in self.hotkeys.iter() {
            lines.push(format!("hotkey.{}={}", action.id(), hotkey.format()));
        }

        for entry in &self.recent_files {
            let path_str = entry.path.to_string_lossy();
            if !path_str.contains('\n') && !path_str.contains('\r') {
                lines.push(format!("recent={}|{}", entry.modified_unix, path_str));
            }
        }

        let _ = fs::write(path, lines.join("\n") + "\n");
    }
}

fn config_file_path() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok();
    let local_appdata = std::env::var("LOCALAPPDATA").ok();
    let user_profile = std::env::var("USERPROFILE").ok();
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let home = std::env::var("HOME").ok();

    let resolved = resolve_config_file_path(
        cfg!(target_os = "windows"),
        appdata.as_deref(),
        local_appdata.as_deref(),
        user_profile.as_deref(),
        xdg.as_deref(),
        home.as_deref(),
    );
    resolved
}

fn resolve_config_file_path(
    is_windows: bool,
    appdata: Option<&str>,
    local_appdata: Option<&str>,
    user_profile: Option<&str>,
    xdg: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    if is_windows {
        if let Some(dir) = appdata.filter(|value| !value.trim().is_empty()) {
            let path = PathBuf::from(dir).join("skinbench").join("settings.cfg");
            return Some(path);
        }
        if let Some(dir) = local_appdata.filter(|value| !value.trim().is_empty()) {
            let path = PathBuf::from(dir).join("skinbench").join("settings.cfg");
            return Some(path);
        }
        if let Some(dir) = user_profile.filter(|value| !value.trim().is_empty()) {
            let path = PathBuf::from(dir)
                .join(".config")
                .join("skinbench")
                .join("settings.cfg");
            return Some(path);
        }
        return None;
    }

    if let Some(dir) = xdg.filter(|value| !value.trim().is_empty()) {
        let path = PathBuf::from(dir).join("skinbench").join("settings.cfg");
        return Some(path);
    }
    if let Some(dir) = home.filter(|value| !value.trim().is_empty()) {
        let path = PathBuf::from(dir)
            .join(".config")
            .join("skinbench")
            .join("settings.cfg");
        return Some(path);
    }
    None
}

fn format_hex_rgb(color: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

fn parse_hex_rgb(raw: &str) -> Option<Color32> {
    let hex = raw.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

pub fn capture_pressed_key(input: &InputState) -> Option<Hotkey> {
    for &key in ALL_BINDABLE_KEYS {
        if input.key_pressed(key) {
            return Some(Hotkey {
                ctrl: input.modifiers.ctrl || input.modifiers.command,
                shift: input.modifiers.shift,
                alt: input.modifiers.alt,
                key,
            });
        }
    }
    None
}

const ALL_BINDABLE_KEYS: &[Key] = &[
    Key::A,
    Key::B,
    Key::C,
    Key::D,
    Key::E,
    Key::F,
    Key::G,
    Key::H,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::M,
    Key::N,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::V,
    Key::W,
    Key::X,
    Key::Y,
    Key::Z,
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
    Key::Space,
    Key::Tab,
    Key::Enter,
    Key::Escape,
    Key::Backspace,
    Key::Delete,
    Key::Insert,
    Key::Home,
    Key::End,
    Key::PageUp,
    Key::PageDown,
    Key::ArrowUp,
    Key::ArrowDown,
    Key::ArrowLeft,
    Key::ArrowRight,
    Key::OpenBracket,
    Key::CloseBracket,
    Key::Comma,
    Key::Period,
    Key::Slash,
    Key::Backslash,
    Key::Semicolon,
    Key::Quote,
    Key::Backtick,
    Key::Minus,
    Key::Plus,
    Key::Equals,
];

fn key_to_label(key: Key) -> &'static str {
    match key {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::Escape => "Esc",
        Key::Backspace => "Backspace",
        Key::Delete => "Del",
        Key::Insert => "Ins",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PgUp",
        Key::PageDown => "PgDn",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Backslash => "\\",
        Key::Semicolon => ";",
        Key::Quote => "'",
        Key::Backtick => "`",
        Key::Minus => "-",
        Key::Plus => "+",
        Key::Equals => "=",
        _ => "?",
    }
}

fn label_to_key(label: &str) -> Option<Key> {
    match label.trim().to_ascii_lowercase().as_str() {
        "a" => Some(Key::A),
        "b" => Some(Key::B),
        "c" => Some(Key::C),
        "d" => Some(Key::D),
        "e" => Some(Key::E),
        "f" => Some(Key::F),
        "g" => Some(Key::G),
        "h" => Some(Key::H),
        "i" => Some(Key::I),
        "j" => Some(Key::J),
        "k" => Some(Key::K),
        "l" => Some(Key::L),
        "m" => Some(Key::M),
        "n" => Some(Key::N),
        "o" => Some(Key::O),
        "p" => Some(Key::P),
        "q" => Some(Key::Q),
        "r" => Some(Key::R),
        "s" => Some(Key::S),
        "t" => Some(Key::T),
        "u" => Some(Key::U),
        "v" => Some(Key::V),
        "w" => Some(Key::W),
        "x" => Some(Key::X),
        "y" => Some(Key::Y),
        "z" => Some(Key::Z),
        "0" => Some(Key::Num0),
        "1" => Some(Key::Num1),
        "2" => Some(Key::Num2),
        "3" => Some(Key::Num3),
        "4" => Some(Key::Num4),
        "5" => Some(Key::Num5),
        "6" => Some(Key::Num6),
        "7" => Some(Key::Num7),
        "8" => Some(Key::Num8),
        "9" => Some(Key::Num9),
        "f1" => Some(Key::F1),
        "f2" => Some(Key::F2),
        "f3" => Some(Key::F3),
        "f4" => Some(Key::F4),
        "f5" => Some(Key::F5),
        "f6" => Some(Key::F6),
        "f7" => Some(Key::F7),
        "f8" => Some(Key::F8),
        "f9" => Some(Key::F9),
        "f10" => Some(Key::F10),
        "f11" => Some(Key::F11),
        "f12" => Some(Key::F12),
        "space" => Some(Key::Space),
        "tab" => Some(Key::Tab),
        "enter" => Some(Key::Enter),
        "esc" | "escape" => Some(Key::Escape),
        "backspace" => Some(Key::Backspace),
        "del" | "delete" => Some(Key::Delete),
        "ins" | "insert" => Some(Key::Insert),
        "home" => Some(Key::Home),
        "end" => Some(Key::End),
        "pgup" | "pageup" => Some(Key::PageUp),
        "pgdn" | "pagedown" => Some(Key::PageDown),
        "up" | "arrowup" => Some(Key::ArrowUp),
        "down" | "arrowdown" => Some(Key::ArrowDown),
        "left" | "arrowleft" => Some(Key::ArrowLeft),
        "right" | "arrowright" => Some(Key::ArrowRight),
        "[" | "openbracket" => Some(Key::OpenBracket),
        "]" | "closebracket" => Some(Key::CloseBracket),
        "," | "comma" => Some(Key::Comma),
        "." | "period" => Some(Key::Period),
        "/" | "slash" => Some(Key::Slash),
        "\\" | "backslash" => Some(Key::Backslash),
        ";" | "semicolon" => Some(Key::Semicolon),
        "'" | "quote" => Some(Key::Quote),
        "`" | "backtick" => Some(Key::Backtick),
        "-" | "minus" => Some(Key::Minus),
        "+" | "plus" => Some(Key::Plus),
        "=" | "equals" => Some(Key::Equals),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_roundtrip_format_and_parse() {
        let cases = [
            Hotkey::new(Key::B),
            Hotkey::ctrl(Key::Z),
            Hotkey::ctrl_shift(Key::S),
            Hotkey::ctrl(Key::Comma),
            Hotkey::new(Key::OpenBracket),
        ];
        for hk in cases {
            let formatted = hk.format();
            let parsed = Hotkey::parse(&formatted).expect("valid hotkey");
            assert_eq!(parsed, hk);
        }
    }

    #[test]
    fn hotkey_conflict_detection() {
        let map = HotkeyMap::default();
        let brush_hk = map.get(HotkeyAction::ToolBrush);
        assert_eq!(
            map.find_conflict(HotkeyAction::ToolEraser, brush_hk),
            Some(HotkeyAction::ToolBrush)
        );
        assert_eq!(map.find_conflict(HotkeyAction::ToolBrush, brush_hk), None);
    }

    #[test]
    fn default_language_is_english() {
        let settings = AppSettings::default();
        assert_eq!(settings.language, Language::En);
    }

    #[test]
    fn resolve_config_path_windows_prefers_appdata() {
        let path = resolve_config_file_path(
            true,
            Some("C:\\Users\\Test\\AppData\\Roaming"),
            Some("C:\\Users\\Test\\AppData\\Local"),
            Some("C:\\Users\\Test"),
            None,
            None,
        );
        assert_eq!(
            path,
            Some(
                PathBuf::from("C:\\Users\\Test\\AppData\\Roaming")
                    .join("skinbench")
                    .join("settings.cfg")
            )
        );
    }

    #[test]
    fn resolve_config_path_windows_fallbacks() {
        let local_path = resolve_config_file_path(
            true,
            Some("   "),
            Some("C:\\Users\\Test\\AppData\\Local"),
            Some("C:\\Users\\Test"),
            None,
            None,
        );
        assert_eq!(
            local_path,
            Some(
                PathBuf::from("C:\\Users\\Test\\AppData\\Local")
                    .join("skinbench")
                    .join("settings.cfg")
            )
        );

        let profile_path = resolve_config_file_path(
            true,
            None,
            None,
            Some("C:\\Users\\Test"),
            None,
            None,
        );
        assert_eq!(
            profile_path,
            Some(
                PathBuf::from("C:\\Users\\Test")
                    .join(".config")
                    .join("skinbench")
                    .join("settings.cfg")
            )
        );
    }

    #[test]
    fn resolve_config_path_unix_prefers_xdg() {
        let xdg_path = resolve_config_file_path(
            false,
            Some("C:\\Ignored"),
            None,
            None,
            Some("/tmp/xdg"),
            Some("/home/test"),
        );
        assert_eq!(xdg_path, Some(PathBuf::from("/tmp/xdg/skinbench/settings.cfg")));

        let home_path = resolve_config_file_path(
            false,
            None,
            None,
            None,
            Some(""),
            Some("/home/test"),
        );
        assert_eq!(
            home_path,
            Some(PathBuf::from("/home/test/.config/skinbench/settings.cfg"))
        );
    }
}
