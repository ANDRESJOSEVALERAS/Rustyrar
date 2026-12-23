#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    En,
    Es,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Es => "es",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let norm = raw.trim().to_ascii_lowercase();
        if norm == "es" || norm.starts_with("es-") || norm.starts_with("es_") {
            Some(Language::Es)
        } else if norm == "en" || norm.starts_with("en-") || norm.starts_with("en_") {
            Some(Language::En)
        } else {
            None
        }
    }

    /// Detects the OS UI language on first launch (falls back to English).
    pub fn detect_system() -> Self {
        #[cfg(windows)]
        {
            // PRIMARYLANGID(LANGID) == lang_id & 0x03FF; LANG_SPANISH == 0x0A
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultUILanguage() -> u16;
            }
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            if (lang_id & 0x03FF) == 0x0A {
                Language::Es
            } else {
                Language::En
            }
        }
        #[cfg(not(windows))]
        {
            let vals: Vec<Option<String>> = ["LC_ALL", "LC_MESSAGES", "LANG"]
                .into_iter()
                .map(|k| std::env::var(k).ok())
                .collect();
            Self::detect_from_env_vars(vals.iter().map(|v| v.as_deref()))
        }
    }

    #[allow(dead_code)]
    fn detect_from_env_vars<'a>(vars: impl IntoIterator<Item = Option<&'a str>>) -> Self {
        for val in vars.into_iter().flatten() {
            if !val.trim().is_empty() {
                return Self::from_code(val).unwrap_or(Language::En);
            }
        }
        Language::En
    }
}

#[allow(dead_code)]
pub struct Strings {
    // Menus
    pub menu_file: &'static str,
    pub menu_open_archive: &'static str,
    pub menu_create_archive: &'static str,
    pub menu_exit: &'static str,
    pub menu_commands: &'static str,
    pub menu_extract_here: &'static str,
    pub menu_extract_to_folder: &'static str,
    pub menu_smart_extract: &'static str,
    pub menu_extract_to: &'static str,
    pub menu_test_archive: &'static str,
    pub menu_tools: &'static str,
    pub menu_clear_view: &'static str,
    pub menu_options: &'static str,
    pub menu_settings: &'static str,
    pub menu_language: &'static str,
    pub menu_theme_light: &'static str,
    pub menu_theme_dark: &'static str,
    pub menu_help: &'static str,
    pub menu_github_repo: &'static str,
    pub menu_about_by: &'static str,

    // Toolbar
    pub tb_add: &'static str,
    pub tb_open: &'static str,
    pub tb_extract_to: &'static str,
    pub tb_smart: &'static str,
    pub tb_test: &'static str,
    pub tb_find: &'static str,
    pub tb_info: &'static str,
    pub tb_settings: &'static str,
    pub tb_settings_update: &'static str,

    // Address bar & Filter
    pub addr_placeholder: &'static str,
    pub filter_hint: &'static str,
    pub find_toast: &'static str,

    // Quick mode & common buttons
    pub quick_creating: &'static str,
    pub quick_extracting: &'static str,
    pub btn_cancel: &'static str,
    pub btn_close: &'static str,

    // Smart extract mode labels
    pub smart_here: &'static str,
    pub smart_to_folder: &'static str,
    pub smart_custom: &'static str,

    // Table headers & entry types
    pub col_name: &'static str,
    pub col_size: &'static str,
    pub col_type: &'static str,
    pub col_packed: &'static str,
    pub col_ratio: &'static str,
    pub col_modified: &'static str,
    pub col_method: &'static str,
    pub type_folder: &'static str,
    pub type_file: &'static str,

    // Empty state
    pub empty_title: &'static str,
    pub empty_subtitle: &'static str,
    pub btn_open_archive: &'static str,
    pub btn_create_archive: &'static str,

    // Create archive modal
    pub create_window_title: &'static str,
    pub btn_add_files: &'static str,
    pub btn_add_folder: &'static str,
    pub btn_clear: &'static str,
    pub create_no_inputs: &'static str,
    pub lbl_format: &'static str,
    pub rar_using_prefix: &'static str,
    pub rar_requires_notice: &'static str,
    pub btn_configure_settings: &'static str,
    pub lbl_compression: &'static str,
    pub level_store: &'static str,
    pub level_fast: &'static str,
    pub level_normal: &'static str,
    pub level_max: &'static str,
    pub lbl_password_opt: &'static str,

    // Settings modal
    pub settings_window_title: &'static str,
    pub lbl_language: &'static str,
    pub lbl_color_theme: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub rar_section_title: &'static str,
    pub rar_section_desc: &'static str,
    pub btn_browse: &'static str,
    pub btn_autodetect: &'static str,
    pub rar_status_found: &'static str,
    pub rar_status_missing: &'static str,
    pub rar_not_configured_err: &'static str,
    pub rar_not_found_err: &'static str,
    pub ctx_menu_checkbox: &'static str,
    pub updates_title: &'static str,
    pub btn_check_now: &'static str,
    pub updates_checking: &'static str,
    pub btn_download_install: &'static str,
    pub updates_latest: &'static str,
    pub about_prefix: &'static str,

    // Status messages
    pub status_testing: &'static str,
    pub status_zero_webview: &'static str,

    // Dialog titles & filters
    pub dlg_open_archive_title: &'static str,
    pub dlg_supported_archives: &'static str,
    pub dlg_all_files: &'static str,
    pub dlg_pick_files_title: &'static str,
    pub dlg_pick_extract_folder: &'static str,
    pub dlg_pick_compress_folder: &'static str,
    pub dlg_save_archive_title: &'static str,
    pub dlg_archive_filter: &'static str,
    pub dlg_pick_rar_win: &'static str,
    pub dlg_pick_rar_linux: &'static str,

    // Windows context menu labels
    pub ctx_compress: &'static str,
    pub ctx_open: &'static str,
    pub ctx_extract_here: &'static str,
    pub ctx_extract_folder: &'static str,
}

const EN: Strings = Strings {
    menu_file: "File",
    menu_open_archive: "Open Archive...",
    menu_create_archive: "Create Archive...",
    menu_exit: "Exit",
    menu_commands: "Commands",
    menu_extract_here: "Extract Here",
    menu_extract_to_folder: "Extract to Folder",
    menu_smart_extract: "Smart Extract (BandiZip-style)",
    menu_extract_to: "Extract To...",
    menu_test_archive: "Test Archive",
    menu_tools: "Tools",
    menu_clear_view: "Clear Current View",
    menu_options: "Options",
    menu_settings: "Settings...",
    menu_language: "Language",
    menu_theme_light: "Light Theme (Classic WinRAR)",
    menu_theme_dark: "Dark Theme",
    menu_help: "Help",
    menu_github_repo: "GitHub Repository",
    menu_about_by: "by Sujalx7",

    tb_add: "Add",
    tb_open: "Open",
    tb_extract_to: "Extract To",
    tb_smart: "Smart",
    tb_test: "Test",
    tb_find: "Find",
    tb_info: "Info",
    tb_settings: "Settings",
    tb_settings_update: "Settings*",

    addr_placeholder: "Drop an archive here or click Open...",
    filter_hint: "Filter entries...",
    find_toast: "Type in the Filter box on the right to search entries.",

    quick_creating: "RustyRAR — Creating Archive",
    quick_extracting: "RustyRAR — Extracting",
    btn_cancel: "Cancel",
    btn_close: "Close",

    smart_here: "Here (single root item)",
    smart_to_folder: "New subfolder (multiple items)",
    smart_custom: "Custom",

    col_name: "Name",
    col_size: "Size",
    col_type: "Type",
    col_packed: "Packed",
    col_ratio: "Ratio",
    col_modified: "Modified",
    col_method: "Method",
    type_folder: "File folder",
    type_file: "File",

    empty_title: "Drop an archive here to open",
    empty_subtitle: "Supports ZIP, RAR (extract), 7Z, TAR, TAR.GZ, TAR.ZST, GZ, and ZST",
    btn_open_archive: "Open Archive",
    btn_create_archive: "Create Archive",

    create_window_title: "Create Archive",
    btn_add_files: "Add Files",
    btn_add_folder: "Add Folder",
    btn_clear: "Clear",
    create_no_inputs: "No files or folders selected.",
    lbl_format: "Format:",
    rar_using_prefix: "Using external Rar.exe:",
    rar_requires_notice: "Creating .rar requires WinRAR's external Rar.exe.",
    btn_configure_settings: "Configure in Settings",
    lbl_compression: "Compression:",
    level_store: "Store",
    level_fast: "Fast",
    level_normal: "Normal",
    level_max: "Max",
    lbl_password_opt: "Password (optional):",

    settings_window_title: "Settings",
    lbl_language: "Language:",
    lbl_color_theme: "Color theme:",
    theme_dark: "Dark",
    theme_light: "Light",
    rar_section_title: "External RAR Encoder (optional, Total Commander style)",
    rar_section_desc: "Point to WinRAR's Rar.exe to enable creating .rar archives without bundling proprietary code.",
    btn_browse: "Browse...",
    btn_autodetect: "Auto-detect",
    rar_status_found: "Status: Rar.exe found — creating .rar archives is enabled.",
    rar_status_missing: "Status: Not configured (extracting .rar still works built-in).",
    rar_not_configured_err: "External Rar.exe not configured. Set its path in Settings.",
    rar_not_found_err: "Rar.exe not found in default WinRAR paths or PATH.",
    ctx_menu_checkbox: "Windows Explorer right-click menu (HKCU, no admin)",
    updates_title: "Updates",
    btn_check_now: "Check now",
    updates_checking: "Checking GitHub Releases...",
    btn_download_install: "Download & Install Update",
    updates_latest: "You are on the latest version.",
    about_prefix: "About RustyRAR by Sujalx7 —",

    status_testing: "Testing archive integrity...",
    status_zero_webview: "Zero WebView2",

    dlg_open_archive_title: "Open Archive — RustyRAR",
    dlg_supported_archives: "Supported Archives",
    dlg_all_files: "All Files",
    dlg_pick_files_title: "Select Files to Compress",
    dlg_pick_extract_folder: "Select Extract Folder",
    dlg_pick_compress_folder: "Select Folder to Compress",
    dlg_save_archive_title: "Save Archive — RustyRAR",
    dlg_archive_filter: "Archive",
    dlg_pick_rar_win: "Select WinRAR Rar.exe",
    dlg_pick_rar_linux: "Select external rar executable",

    ctx_compress: "Compress with RustyRAR",
    ctx_open: "Open with RustyRAR",
    ctx_extract_here: "Extract Here (RustyRAR)",
    ctx_extract_folder: "Extract to Folder (RustyRAR)",
};

const ES: Strings = Strings {
    menu_file: "Archivo",
    menu_open_archive: "Abrir archivo...",
    menu_create_archive: "Crear archivo...",
    menu_exit: "Salir",
    menu_commands: "Comandos",
    menu_extract_here: "Extraer aquí",
    menu_extract_to_folder: "Extraer en carpeta",
    menu_smart_extract: "Extracción inteligente (estilo BandiZip)",
    menu_extract_to: "Extraer en...",
    menu_test_archive: "Probar archivo",
    menu_tools: "Herramientas",
    menu_clear_view: "Limpiar vista actual",
    menu_options: "Opciones",
    menu_settings: "Ajustes...",
    menu_language: "Idioma",
    menu_theme_light: "Tema claro (WinRAR clásico)",
    menu_theme_dark: "Tema oscuro",
    menu_help: "Ayuda",
    menu_github_repo: "Repositorio de GitHub",
    menu_about_by: "por Sujalx7",

    tb_add: "Añadir",
    tb_open: "Abrir",
    tb_extract_to: "Extraer en",
    tb_smart: "Inteligente",
    tb_test: "Probar",
    tb_find: "Buscar",
    tb_info: "Info",
    tb_settings: "Ajustes",
    tb_settings_update: "Ajustes*",

    addr_placeholder: "Arrastra un archivo aquí o haz clic en Abrir...",
    filter_hint: "Filtrar elementos...",
    find_toast: "Escribe en el cuadro de filtro a la derecha para buscar elementos.",

    quick_creating: "RustyRAR — Creando archivo",
    quick_extracting: "RustyRAR — Extrayendo",
    btn_cancel: "Cancelar",
    btn_close: "Cerrar",

    smart_here: "Aquí (un solo elemento raíz)",
    smart_to_folder: "Nueva subcarpeta (varios elementos)",
    smart_custom: "Personalizada",

    col_name: "Nombre",
    col_size: "Tamaño",
    col_type: "Tipo",
    col_packed: "Comprimido",
    col_ratio: "Ratio",
    col_modified: "Modificado",
    col_method: "Método",
    type_folder: "Carpeta de archivos",
    type_file: "Archivo",

    empty_title: "Arrastra un archivo aquí para abrirlo",
    empty_subtitle: "Compatible con ZIP, RAR (extracción), 7Z, TAR, TAR.GZ, TAR.ZST, GZ y ZST",
    btn_open_archive: "Abrir archivo",
    btn_create_archive: "Crear archivo",

    create_window_title: "Crear archivo",
    btn_add_files: "Añadir archivos",
    btn_add_folder: "Añadir carpeta",
    btn_clear: "Limpiar",
    create_no_inputs: "No hay archivos ni carpetas seleccionados.",
    lbl_format: "Formato:",
    rar_using_prefix: "Usando Rar.exe externo:",
    rar_requires_notice: "Crear archivos .rar requiere el ejecutable externo Rar.exe de WinRAR.",
    btn_configure_settings: "Configurar en Ajustes",
    lbl_compression: "Compresión:",
    level_store: "Sin compresión",
    level_fast: "Rápida",
    level_normal: "Normal",
    level_max: "Máxima",
    lbl_password_opt: "Contraseña (opcional):",

    settings_window_title: "Ajustes",
    lbl_language: "Idioma:",
    lbl_color_theme: "Tema de color:",
    theme_dark: "Oscuro",
    theme_light: "Claro",
    rar_section_title: "Codificador RAR externo (opcional, estilo Total Commander)",
    rar_section_desc: "Indica la ruta de Rar.exe de WinRAR para crear archivos .rar sin incluir código propietario.",
    btn_browse: "Examinar...",
    btn_autodetect: "Autodetectar",
    rar_status_found: "Estado: Rar.exe encontrado — la creación de archivos .rar está habilitada.",
    rar_status_missing: "Estado: No configurado (la extracción de .rar sigue funcionando de forma nativa).",
    rar_not_configured_err: "Rar.exe externo no configurado. Establece su ruta en Ajustes.",
    rar_not_found_err: "No se encontró Rar.exe en las rutas predeterminadas de WinRAR ni en PATH.",
    ctx_menu_checkbox: "Menú contextual del Explorador de Windows (HKCU, sin administrador)",
    updates_title: "Actualizaciones",
    btn_check_now: "Comprobar ahora",
    updates_checking: "Comprobando lanzamientos en GitHub...",
    btn_download_install: "Descargar e instalar actualización",
    updates_latest: "Tienes la última versión.",
    about_prefix: "Acerca de RustyRAR por Sujalx7 —",

    status_testing: "Probando integridad del archivo...",
    status_zero_webview: "Sin WebView2",

    dlg_open_archive_title: "Abrir archivo — RustyRAR",
    dlg_supported_archives: "Archivos compatibles",
    dlg_all_files: "Todos los archivos",
    dlg_pick_files_title: "Seleccionar archivos para comprimir",
    dlg_pick_extract_folder: "Seleccionar carpeta de extracción",
    dlg_pick_compress_folder: "Seleccionar carpeta para comprimir",
    dlg_save_archive_title: "Guardar archivo — RustyRAR",
    dlg_archive_filter: "Archivo",
    dlg_pick_rar_win: "Seleccionar Rar.exe de WinRAR",
    dlg_pick_rar_linux: "Seleccionar ejecutable rar externo",

    ctx_compress: "Comprimir con RustyRAR",
    ctx_open: "Abrir con RustyRAR",
    ctx_extract_here: "Extraer aquí (RustyRAR)",
    ctx_extract_folder: "Extraer en carpeta (RustyRAR)",
};

pub fn tr(lang: Language) -> &'static Strings {
    match lang {
        Language::En => &EN,
        Language::Es => &ES,
    }
}

pub fn fmt_opened(lang: Language, name: &str, count: usize) -> String {
    match lang {
        Language::En => format!("Opened {name} ({count} files)"),
        Language::Es => format!("Abierto {name} ({count} archivos)"),
    }
}

pub fn fmt_extracting(lang: Language, name: &str) -> String {
    match lang {
        Language::En => format!("Extracting {name}..."),
        Language::Es => format!("Extrayendo {name}..."),
    }
}

pub fn fmt_extracted(lang: Language, files: u64, size: &str, secs: f64) -> String {
    match lang {
        Language::En => format!("Extracted {files} files ({size}) in {secs:.2}s"),
        Language::Es => format!("Extraídos {files} archivos ({size}) en {secs:.2}s"),
    }
}

pub fn fmt_creating(lang: Language, name: &str) -> String {
    match lang {
        Language::En => format!("Creating {name}..."),
        Language::Es => format!("Creando {name}..."),
    }
}

pub fn fmt_created_full(lang: Language, name: &str, files: u64, size: &str, secs: f64) -> String {
    match lang {
        Language::En => format!("Created {name} ({files} files, {size}) in {secs:.2}s"),
        Language::Es => format!("Creado {name} ({files} archivos, {size}) en {secs:.2}s"),
    }
}

pub fn fmt_created_short(lang: Language, name: &str, size: &str) -> String {
    match lang {
        Language::En => format!("Created {name} ({size})"),
        Language::Es => format!("Creado {name} ({size})"),
    }
}

pub fn fmt_integrity_ok(lang: Language, files: u64, size: &str) -> String {
    match lang {
        Language::En => format!("Integrity OK: {files} files verified ({size})"),
        Language::Es => format!("Integridad correcta: {files} archivos verificados ({size})"),
    }
}

pub fn fmt_smart_toast(lang: Language, mode_lbl: &str) -> String {
    match lang {
        Language::En => format!("Smart Extract → {mode_lbl}"),
        Language::Es => format!("Extracción inteligente → {mode_lbl}"),
    }
}

pub fn fmt_status_summary(
    lang: Language,
    folders: usize,
    files: usize,
    unpacked: &str,
    packed: &str,
    fmt: &str,
) -> String {
    match lang {
        Language::En => format!(
            "Total {folders} folders and {files} files  •  {unpacked} unpacked ({packed} packed, {fmt})"
        ),
        Language::Es => format!(
            "Total {folders} carpetas y {files} archivos  •  {unpacked} sin comprimir ({packed} comprimido, {fmt})"
        ),
    }
}

pub fn fmt_ext_file(lang: Language, ext: &str) -> String {
    match lang {
        Language::En => format!("{ext} File"),
        Language::Es => format!("Archivo {ext}"),
    }
}

pub fn fmt_found_rar(lang: Language, path: &str) -> String {
    match lang {
        Language::En => format!("Found Rar.exe: {path}"),
        Language::Es => format!("Rar.exe encontrado: {path}"),
    }
}

#[cfg(windows)]
pub fn fmt_current_version(lang: Language, ver: &str) -> String {
    match lang {
        Language::En => format!("Current: v{ver}"),
        Language::Es => format!("Actual: v{ver}"),
    }
}

#[cfg(windows)]
pub fn fmt_new_version(lang: Language, ver: &str) -> String {
    match lang {
        Language::En => format!("New version v{ver} available!"),
        Language::Es => format!("¡Nueva versión v{ver} disponible!"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_code_roundtrip() {
        assert_eq!(Language::from_code("en"), Some(Language::En));
        assert_eq!(Language::from_code("en-US"), Some(Language::En));
        assert_eq!(Language::from_code("es"), Some(Language::Es));
        assert_eq!(Language::from_code("es-ES"), Some(Language::Es));
        assert_eq!(Language::from_code("es_MX.UTF-8"), Some(Language::Es));
        assert_eq!(Language::from_code("fr"), None);
        assert_eq!(Language::En.code(), "en");
        assert_eq!(Language::Es.code(), "es");
    }

    #[test]
    fn env_locale_precedence_respects_first_nonempty() {
        assert_eq!(
            Language::detect_from_env_vars([Some("C"), None, Some("es_ES.UTF-8")]),
            Language::En
        );
        assert_eq!(
            Language::detect_from_env_vars([Some(""), None, Some("es_ES.UTF-8")]),
            Language::Es
        );
        assert_eq!(
            Language::detect_from_env_vars([None, Some("es_MX"), Some("en_US")]),
            Language::Es
        );
        assert_eq!(
            Language::detect_from_env_vars([None, None, None]),
            Language::En
        );
    }

    #[test]
    fn translations_are_populated() {
        for lang in [Language::En, Language::Es] {
            let s = tr(lang);
            assert!(!s.menu_file.is_empty());
            assert!(!s.tb_extract_to.is_empty());
            assert!(!s.settings_window_title.is_empty());
            assert!(!s.ctx_extract_here.is_empty());
        }
    }
}
