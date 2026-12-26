#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    En,
    Ru,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Self::En),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::En => &EN,
            Self::Ru => &RU,
        }
    }

    pub fn unsupported_skin_size(self, width: u32, height: u32) -> String {
        match self {
            Self::En => {
                format!("Only 64x64 or 64x32 skins are supported (file {width}x{height})")
            }
            Self::Ru => {
                format!("Поддерживаются только скины 64x64 или 64x32 (файл {width}x{height})")
            }
        }
    }

    pub fn failed_to_open_file(self, err: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Failed to open file: {err}"),
            Self::Ru => format!("Не удалось открыть файл: {err}"),
        }
    }

    pub fn failed_to_save_png(self, err: &dyn std::fmt::Display) -> String {
        match self {
            Self::En => format!("Failed to save PNG: {err}"),
            Self::Ru => format!("Не удалось сохранить PNG: {err}"),
        }
    }

    pub fn unsaved_prompt_body(self, file_name: &str, action_desc: &str) -> String {
        match self {
            Self::En => {
                format!("\"{file_name}\" has unsaved changes. Save them before you {action_desc}?")
            }
            Self::Ru => format!(
                "В «{file_name}» есть несохранённые изменения. Сохранить их перед тем, как {action_desc}?"
            ),
        }
    }
}

pub struct Strings {
    pub new_skin_name: &'static str,

    // Top bar & file menu
    pub new_skin_tooltip: &'static str,
    pub new_mannequin: &'static str,
    pub new_blank: &'static str,
    pub open_png: &'static str,
    pub save_png: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub settings_tooltip: &'static str,

    // Status messages
    pub selection_copied: &'static str,
    pub pasted_from_clipboard: &'static str,
    pub finish_system_dialog_first: &'static str,
    pub created_new_mannequin: &'static str,
    pub created_blank_skin: &'static str,
    pub saved: &'static str,
    pub skin_saved: &'static str,
    pub loaded_64x32: &'static str,
    pub skin_loaded: &'static str,
    pub selection_works_on_2d: &'static str,
    pub opengl_unavailable: &'static str,
    pub opengl_context_missing: &'static str,

    // File dialogs
    pub dialog_open_title: &'static str,
    pub dialog_save_title: &'static str,
    pub dialog_png_filter: &'static str,

    // Unsaved modal
    pub unsaved_title: &'static str,
    pub action_create_new: &'static str,
    pub action_open_other: &'static str,
    pub action_close_app: &'static str,
    pub btn_save: &'static str,
    pub btn_dont_save: &'static str,
    pub btn_cancel: &'static str,

    // Tool options
    pub opt_size: &'static str,
    pub opt_square: &'static str,
    pub opt_circle: &'static str,
    pub opt_strength: &'static str,
    pub opt_density: &'static str,
    pub opt_tolerance: &'static str,
    pub opt_filled: &'static str,
    pub opt_outline: &'static str,
    pub eyedropper_hint: &'static str,
    pub selection_hint: &'static str,
    pub mirror_x_tooltip: &'static str,
    pub uv_lock_tooltip: &'static str,
    pub overwrite_alpha: &'static str,
    pub overwrite_alpha_tooltip: &'static str,

    // Panels
    pub panel_body_parts: &'static str,
    pub btn_all: &'static str,
    pub btn_all_tooltip: &'static str,
    pub overlay_toggle_tooltip: &'static str,
    pub part_hide: &'static str,
    pub part_show: &'static str,
    pub part_isolate: &'static str,
    pub panel_color_palette: &'static str,
    pub panel_uv_map: &'static str,

    // 3D viewport
    pub classic_arms_tooltip: &'static str,
    pub slim_arms_tooltip: &'static str,
    pub reset_camera_tooltip: &'static str,
    pub floor_grid_tooltip: &'static str,
    pub pixel_grid_3d_tooltip: &'static str,
    pub toggle_overlay_3d_tooltip: &'static str,

    // Color picker
    pub primary_color: &'static str,
    pub swap_colors: &'static str,
    pub secondary_color: &'static str,
    pub alpha_label: &'static str,
    pub palette_title: &'static str,
    pub recent_title: &'static str,

    // UV editor
    pub uv_pixel_grid: &'static str,
    pub uv_highlight_parts: &'static str,
    pub uv_fit_texture: &'static str,
    pub uv_copy_selection: &'static str,
    pub uv_paste: &'static str,
    pub uv_flip_h: &'static str,
    pub uv_flip_v: &'static str,
    pub uv_clear_selection: &'static str,

    // Settings window
    pub settings_title: &'static str,
    pub tab_general: &'static str,
    pub tab_appearance: &'static str,
    pub tab_hotkeys: &'static str,
    pub language_label: &'static str,
    pub language_hint: &'static str,
    pub theme_preset_label: &'static str,
    pub preset_oled: &'static str,
    pub preset_dark_slate: &'static str,
    pub preset_light: &'static str,
    pub preset_custom: &'static str,
    pub accent_color_label: &'static str,
    pub custom_colors_label: &'static str,
    pub color_viewport_bg: &'static str,
    pub color_panel_bg: &'static str,
    pub color_surface_bg: &'static str,
    pub color_hover_bg: &'static str,
    pub color_border: &'static str,
    pub color_border_strong: &'static str,
    pub color_text_primary: &'static str,
    pub color_text_muted: &'static str,
    pub btn_reset_theme: &'static str,
    pub hotkeys_hint: &'static str,
    pub hotkey_listening: &'static str,
    pub hotkey_conflict_prefix: &'static str,
    pub btn_reset_hotkeys: &'static str,
    pub btn_close: &'static str,

    // Blur setting
    pub blur_label: &'static str,
    pub blur_hint: &'static str,

    // Main menu & navigation
    pub home_tooltip: &'static str,
    pub action_return_menu: &'static str,
    pub menu_subtitle: &'static str,
    pub menu_new_skin: &'static str,
    pub menu_model_format: &'static str,
    pub menu_classic_title: &'static str,
    pub menu_classic_desc: &'static str,
    pub menu_slim_title: &'static str,
    pub menu_slim_desc: &'static str,
    pub menu_create_mannequin: &'static str,
    pub menu_create_blank: &'static str,
    pub menu_open_file: &'static str,
    pub menu_recent_files: &'static str,
    pub menu_recent_empty: &'static str,
    pub menu_clear_recent: &'static str,
    pub menu_file_missing: &'static str,
    pub menu_back_to_editor: &'static str,
}

pub const EN: Strings = Strings {
    new_skin_name: "New Skin",

    new_skin_tooltip: "New skin",
    new_mannequin: "New mannequin (base)",
    new_blank: "New blank (transparent)",
    open_png: "Open PNG",
    save_png: "Save PNG",
    undo: "Undo",
    redo: "Redo",
    settings_tooltip: "Settings",

    selection_copied: "Selection copied",
    pasted_from_clipboard: "Pasted from clipboard",
    finish_system_dialog_first: "Finish file selection in the system dialog first",
    created_new_mannequin: "Created new mannequin",
    created_blank_skin: "Created blank skin",
    saved: "Saved",
    skin_saved: "Skin saved",
    loaded_64x32: "Loaded 64x32 skin and converted to 64x64",
    skin_loaded: "Skin loaded",
    selection_works_on_2d: "Selection tool works on the 2D UV map on the right",
    opengl_unavailable: "OpenGL (glow) unavailable",
    opengl_context_missing: "OpenGL context was not provided by eframe",

    dialog_open_title: "Open PNG skin",
    dialog_save_title: "Save PNG skin",
    dialog_png_filter: "PNG skin",

    unsaved_title: "Unsaved changes",
    action_create_new: "create a new skin",
    action_open_other: "open another file",
    action_close_app: "close the application",
    btn_save: "Save",
    btn_dont_save: "Don't save",
    btn_cancel: "Cancel",

    opt_size: "Size:",
    opt_square: "Square",
    opt_circle: "Circle",
    opt_strength: "Strength:",
    opt_density: "Density:",
    opt_tolerance: "Tolerance:",
    opt_filled: "Filled",
    opt_outline: "Outline",
    eyedropper_hint: "Click on the 3D model or 2D UV map (or hold Alt)",
    selection_hint: "Select an area on the 2D canvas",
    mirror_x_tooltip: "Mirror X (symmetry)",
    uv_lock_tooltip: "Lock brush to current face (UV Lock)",
    overwrite_alpha: "Overwrite alpha",
    overwrite_alpha_tooltip: "Replace color with alpha instead of blending",

    panel_body_parts: "BODY PARTS",
    btn_all: "All",
    btn_all_tooltip: "Show all parts and layers",
    overlay_toggle_tooltip: "Toggle entire 2nd layer (Overlay)",
    part_hide: "Hide",
    part_show: "Show",
    part_isolate: "Isolate part",
    panel_color_palette: "COLOR & PALETTE",
    panel_uv_map: "2D UV MAP (64x64)",

    classic_arms_tooltip: "Classic 4px arms",
    slim_arms_tooltip: "Slim 3px arms (Alex)",
    reset_camera_tooltip: "Reset 3D camera",
    floor_grid_tooltip: "Floor grid",
    pixel_grid_3d_tooltip: "Pixel grid on 3D model",
    toggle_overlay_3d_tooltip: "Show/hide 2nd layer (hat, jacket, sleeves, pants)",

    primary_color: "Primary color",
    swap_colors: "Swap colors",
    secondary_color: "Secondary color (click to set primary)",
    alpha_label: "Alpha",
    palette_title: "Palette",
    recent_title: "Recent",

    uv_pixel_grid: "2D pixel grid",
    uv_highlight_parts: "Highlight body part UV regions",
    uv_fit_texture: "Fit 64x64 texture",
    uv_copy_selection: "Copy selection",
    uv_paste: "Paste",
    uv_flip_h: "Flip selection horizontally",
    uv_flip_v: "Flip selection vertically",
    uv_clear_selection: "Clear selection",

    settings_title: "Settings",
    tab_general: "General",
    tab_appearance: "Appearance",
    tab_hotkeys: "Hotkeys",
    language_label: "Language",
    language_hint: "Interface language (changes apply immediately)",
    theme_preset_label: "Theme preset",
    preset_oled: "OLED Black",
    preset_dark_slate: "Dark Slate",
    preset_light: "Light",
    preset_custom: "Custom",
    accent_color_label: "Accent color",
    custom_colors_label: "Custom colors",
    color_viewport_bg: "Viewport background",
    color_panel_bg: "Panel background",
    color_surface_bg: "Surface background",
    color_hover_bg: "Hover background",
    color_border: "Border",
    color_border_strong: "Strong border",
    color_text_primary: "Primary text",
    color_text_muted: "Muted text",
    btn_reset_theme: "Reset theme",
    hotkeys_hint: "Click a shortcut button and press a new key combination (Esc to cancel).",
    hotkey_listening: "Press key...",
    hotkey_conflict_prefix: "Conflicts with: ",
    btn_reset_hotkeys: "Reset hotkeys",
    btn_close: "Close",

    blur_label: "Blur effect",
    blur_hint: "Frosted glass backdrop under modals and overlays",

    home_tooltip: "Main Menu",
    action_return_menu: "return to the main menu",
    menu_subtitle: "Minimalist Minecraft Skin Editor",
    menu_new_skin: "Create New Skin",
    menu_model_format: "Model Format",
    menu_classic_title: "Classic",
    menu_classic_desc: "4px arms (Steve)",
    menu_slim_title: "Slim",
    menu_slim_desc: "3px arms (Alex)",
    menu_create_mannequin: "Create Mannequin",
    menu_create_blank: "Blank Skin",
    menu_open_file: "Open PNG...",
    menu_recent_files: "Recent Files",
    menu_recent_empty: "No recently modified files yet",
    menu_clear_recent: "Clear",
    menu_file_missing: "File not found",
    menu_back_to_editor: "Back to Editor",
};

pub const RU: Strings = Strings {
    new_skin_name: "Новый скин",

    new_skin_tooltip: "Новый скин",
    new_mannequin: "Новый манекен (базовый)",
    new_blank: "Новый пустой (прозрачный)",
    open_png: "Открыть PNG",
    save_png: "Сохранить PNG",
    undo: "Отменить",
    redo: "Повторить",
    settings_tooltip: "Настройки",

    selection_copied: "Выделение скопировано",
    pasted_from_clipboard: "Вставлено из буфера",
    finish_system_dialog_first: "Сначала завершите выбор файла в системном окне",
    created_new_mannequin: "Создан новый манекен",
    created_blank_skin: "Создан пустой скин",
    saved: "Сохранено",
    skin_saved: "Скин сохранён",
    loaded_64x32: "Загружен скин 64x32 и преобразован в 64x64",
    skin_loaded: "Скин загружен",
    selection_works_on_2d: "Инструмент выделения работает на 2D-развёртке справа",
    opengl_unavailable: "OpenGL (glow) недоступен",
    opengl_context_missing: "OpenGL контекст не передан eframe",

    dialog_open_title: "Открыть скин PNG",
    dialog_save_title: "Сохранить скин PNG",
    dialog_png_filter: "PNG скин",

    unsaved_title: "Несохранённые изменения",
    action_create_new: "создать новый скин",
    action_open_other: "открыть другой файл",
    action_close_app: "закрыть программу",
    btn_save: "Сохранить",
    btn_dont_save: "Не сохранять",
    btn_cancel: "Отмена",

    opt_size: "Размер:",
    opt_square: "Квадрат",
    opt_circle: "Круг",
    opt_strength: "Сила:",
    opt_density: "Плотн.:",
    opt_tolerance: "Допуск:",
    opt_filled: "Залитый",
    opt_outline: "Контур",
    eyedropper_hint: "Кликните по 3D-модели или 2D-развёртке (либо зажмите Alt)",
    selection_hint: "Выделите область на 2D-холсте",
    mirror_x_tooltip: "Зеркальное рисование по X (симметрия)",
    uv_lock_tooltip: "Ограничить кисть текущей гранью (UV Lock)",
    overwrite_alpha: "Перезапись альфы",
    overwrite_alpha_tooltip: "Заменять цвет вместе с альфой вместо смешивания",

    panel_body_parts: "ЧАСТИ ТЕЛА",
    btn_all: "Все",
    btn_all_tooltip: "Показать все части и слои",
    overlay_toggle_tooltip: "Вкл/выкл весь 2-й слой (Overlay)",
    part_hide: "Скрыть",
    part_show: "Показать",
    part_isolate: "Изолировать элемент",
    panel_color_palette: "ЦВЕТ И ПАЛИТРА",
    panel_uv_map: "2D РАЗВЁРТКА (64x64)",

    classic_arms_tooltip: "Классические руки 4px",
    slim_arms_tooltip: "Тонкие руки 3px (Alex)",
    reset_camera_tooltip: "Сбросить камеру 3D",
    floor_grid_tooltip: "Сетка пола",
    pixel_grid_3d_tooltip: "Сетка пикселей на 3D-модели",
    toggle_overlay_3d_tooltip: "Показать/скрыть 2-й слой (шляпа, куртка, рукава, штаны)",

    primary_color: "Основной цвет",
    swap_colors: "Поменять цвета местами",
    secondary_color: "Вторичный цвет (клик — сделать основным)",
    alpha_label: "Альфа",
    palette_title: "Палитра",
    recent_title: "Недавние",

    uv_pixel_grid: "Сетка пикселей 2D",
    uv_highlight_parts: "Подсветка развёртки частей тела",
    uv_fit_texture: "Вписать текстуру 64x64",
    uv_copy_selection: "Копировать выделение",
    uv_paste: "Вставить",
    uv_flip_h: "Отразить выделение по горизонтали",
    uv_flip_v: "Отразить выделение по вертикали",
    uv_clear_selection: "Очистить выделение",

    settings_title: "Настройки",
    tab_general: "Общие",
    tab_appearance: "Внешний вид",
    tab_hotkeys: "Горячие клавиши",
    language_label: "Язык",
    language_hint: "Язык интерфейса (применяется сразу)",
    theme_preset_label: "Пресет темы",
    preset_oled: "OLED Black",
    preset_dark_slate: "Dark Slate",
    preset_light: "Светлая",
    preset_custom: "Своя",
    accent_color_label: "Акцентный цвет",
    custom_colors_label: "Цвета темы",
    color_viewport_bg: "Фон вьюпорта",
    color_panel_bg: "Фон панелей",
    color_surface_bg: "Фон элементов",
    color_hover_bg: "Фон при наведении",
    color_border: "Рамки",
    color_border_strong: "Выделенные рамки",
    color_text_primary: "Основной текст",
    color_text_muted: "Приглушённый текст",
    btn_reset_theme: "Сбросить тему",
    hotkeys_hint: "Нажмите на кнопку сочетания и введите новую клавишу (Esc — отмена).",
    hotkey_listening: "Нажмите клавишу...",
    hotkey_conflict_prefix: "Конфликт с: ",
    btn_reset_hotkeys: "Сбросить хоткеи",
    btn_close: "Закрыть",

    blur_label: "Эффект размытия (Blur)",
    blur_hint: "Размытие фона под модальными окнами и оверлеями",

    home_tooltip: "Главное меню",
    action_return_menu: "вернуться в главное меню",
    menu_subtitle: "Минималистичный редактор скинов Minecraft",
    menu_new_skin: "Создать скин",
    menu_model_format: "Формат модели",
    menu_classic_title: "Classic",
    menu_classic_desc: "Руки 4px (Steve)",
    menu_slim_title: "Slim",
    menu_slim_desc: "Руки 3px (Alex)",
    menu_create_mannequin: "Создать манекен",
    menu_create_blank: "Пустой скин",
    menu_open_file: "Открыть PNG...",
    menu_recent_files: "Последние файлы",
    menu_recent_empty: "Недавних изменённых файлов пока нет",
    menu_clear_recent: "Очистить",
    menu_file_missing: "Файл не найден",
    menu_back_to_editor: "Вернуться в редактор",
};
