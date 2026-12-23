#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod context_menu;
mod dialogs;
mod i18n;
#[cfg(windows)]
mod updater;

use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, RichText,
    Rounding, ScrollArea, Stroke, Vec2,
};
use i18n::{Language, tr};
use rustyrar_core::{
    create_archive, extract_archive, list_archive, test_archive, ArchiveEntry, ArchiveFormat,
    ArchiveListing, CancelToken, CompressionLevel, CreateOptions, ExtractOptions, ExtractTarget,
    OperationSummary, ProgressTracker, TestSummary,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

const APP_TITLE: &str = "RustyRAR";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_URL: &str = "https://github.com/Sujalx77/Rustyrar";
const ACCENT: Color32 = Color32::from_rgb(234, 113, 40);

fn fmt_bytes(b: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let bf = b as f64;
    if bf >= GB {
        format!("{:.2} GB", bf / GB)
    } else if bf >= MB {
        format!("{:.1} MB", bf / MB)
    } else if bf >= KB {
        format!("{:.1} KB", bf / KB)
    } else {
        format!("{b} B")
    }
}

fn load_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../../desktop/src-tauri/icons/128x128.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

#[cfg(windows)]
fn setup_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".into(), FontData::from_owned(bytes));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\consola.ttf") {
        fonts
            .font_data
            .insert("consola".into(), FontData::from_owned(bytes));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "consola".into());
    }
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone)]
enum LaunchMode {
    Normal(Option<PathBuf>),
    QuickExtract {
        archive: PathBuf,
        target: ExtractTarget,
    },
    QuickCreate {
        output: PathBuf,
        inputs: Vec<PathBuf>,
    },
}

fn parse_launch_mode() -> LaunchMode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.is_empty() {
        return LaunchMode::Normal(None);
    }
    if args[0].eq_ignore_ascii_case(std::ffi::OsStr::new("extract")) {
        let mut to_folder = false;
        let mut archive = None;
        for a in &args[1..] {
            if a == "--to-folder" {
                to_folder = true;
            } else if a == "--here" {
                to_folder = false;
            } else if !a.as_encoded_bytes().starts_with(b"--") {
                archive = Some(PathBuf::from(a));
            }
        }
        if let Some(p) = archive {
            let target = if to_folder {
                ExtractTarget::ToFolder
            } else {
                ExtractTarget::Here
            };
            return LaunchMode::QuickExtract { archive: p, target };
        }
    }
    if args[0].eq_ignore_ascii_case(std::ffi::OsStr::new("create")) && args.len() >= 3 {
        let output = PathBuf::from(&args[1]);
        let inputs = args[2..].iter().map(PathBuf::from).collect();
        return LaunchMode::QuickCreate { output, inputs };
    }
    let p = PathBuf::from(&args[0]);
    if p.exists() {
        LaunchMode::Normal(Some(p))
    } else {
        LaunchMode::Normal(None)
    }
}

enum OpResult {
    Extract(Result<OperationSummary, String>),
    Create(Result<OperationSummary, String>),
    Test(Result<TestSummary, String>),
    #[cfg(windows)]
    Update(Result<updater::UpdateInfo, String>),
}

struct SharedState {
    busy: bool,
    status: String,
    current_file: String,
    progress_pct: f32,
    result: Option<OpResult>,
    done: bool,
    had_error: bool,
}

struct RustyRarApp {
    theme: ThemeMode,
    lang: Language,
    mode: LaunchMode,
    logo_tex: Option<egui::TextureHandle>,

    // Open archive state
    listing: Option<ArchiveListing>,
    archive_password: String,
    filter: String,
    last_error: Option<String>,
    settings_error: Option<String>,
    toast: Option<String>,

    // Create archive modal
    show_create: bool,
    create_inputs: Vec<PathBuf>,
    create_format: ArchiveFormat,
    create_level: CompressionLevel,
    create_password: String,

    // Settings modal
    show_settings: bool,
    rar_exe_path: String,
    #[cfg(windows)]
    ctx_menu_enabled: bool,
    #[cfg(windows)]
    update_info: Option<updater::UpdateInfo>,
    #[cfg(windows)]
    update_checking: bool,
    #[cfg(windows)]
    update_error: Option<String>,
    #[cfg(windows)]
    update_available_dot: bool,

    // Background job state
    cancel: CancelToken,
    shared: Arc<Mutex<SharedState>>,
}

impl RustyRarApp {
    fn new(cc: &eframe::CreationContext<'_>, mode: LaunchMode) -> Self {
        #[cfg(windows)]
        setup_fonts(&cc.egui_ctx);
        let logo_tex = {
            let bytes = include_bytes!("../../../desktop/src-tauri/icons/128x128.png");
            image::load_from_memory(bytes).ok().map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                cc.egui_ctx
                    .load_texture("logo", color_image, egui::TextureOptions::LINEAR)
            })
        };

        #[cfg(windows)]
        let ctx_menu_enabled = context_menu::status().enabled;
        let (saved_rar_opt, saved_lang_opt) = Self::load_settings();
        let saved_rar = saved_rar_opt
            .or_else(|| Self::detect_rar_exe().map(|p| p.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let lang = saved_lang_opt.unwrap_or_else(Language::detect_system);
        let mut app = Self {
            theme: ThemeMode::Dark,
            lang,
            mode: mode.clone(),
            logo_tex,
            listing: None,
            archive_password: String::new(),
            filter: String::new(),
            last_error: None,
            settings_error: None,
            toast: None,
            show_create: false,
            create_inputs: Vec::new(),
            create_format: ArchiveFormat::Zip,
            create_level: CompressionLevel::Normal,
            create_password: String::new(),
            show_settings: false,
            rar_exe_path: saved_rar,
            #[cfg(windows)]
            ctx_menu_enabled,
            #[cfg(windows)]
            update_info: None,
            #[cfg(windows)]
            update_checking: false,
            #[cfg(windows)]
            update_error: None,
            #[cfg(windows)]
            update_available_dot: false,
            cancel: CancelToken::new(),
            shared: Arc::new(Mutex::new(SharedState {
                busy: false,
                status: String::new(),
                current_file: String::new(),
                progress_pct: 0.0,
                result: None,
                done: false,
                had_error: false,
            })),
        };

        match mode {
            LaunchMode::Normal(Some(p)) => app.open_archive(p),
            LaunchMode::QuickExtract { archive, target } => {
                app.start_extract(archive, target, Vec::new(), true);
            }
            LaunchMode::QuickCreate { output, inputs } => {
                app.start_create_direct(inputs, output, ArchiveFormat::Zip, CompressionLevel::Normal, None);
            }
            LaunchMode::Normal(None) => {
                // Silent background update check on startup
                #[cfg(windows)]
                app.trigger_update_check(cc.egui_ctx.clone());
            }
        }
        app
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = match self.theme {
            ThemeMode::Dark => egui::Visuals::dark(),
            ThemeMode::Light => egui::Visuals::light(),
        };
        if self.theme == ThemeMode::Dark {
            visuals.panel_fill = Color32::from_rgb(18, 18, 22);
            visuals.window_fill = Color32::from_rgb(24, 24, 29);
            visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(26, 27, 32);
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(36, 37, 44);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(48, 50, 58);
            visuals.widgets.active.bg_fill = ACCENT;
        }
        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(234, 113, 40, 80);
        visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        ctx.set_visuals(visuals);
    }

    fn open_archive(&mut self, path: PathBuf) {
        let pw = (!self.archive_password.is_empty()).then_some(self.archive_password.as_str());
        match list_archive(&path, pw) {
            Ok(listing) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                self.toast = Some(i18n::fmt_opened(self.lang, &name, listing.entry_count));
                self.listing = Some(listing);
                self.last_error = None;
            }
            Err(e) => {
                self.last_error = Some(e.to_string());
            }
        }
    }

    fn make_tracker(op: &str, shared: Arc<Mutex<SharedState>>) -> ProgressTracker {
        ProgressTracker::new(op, 0, 0, move |ev| {
            if let Ok(mut s) = shared.lock() {
                s.progress_pct = ev.percent as f32;
                s.current_file = ev.current_file;
            }
        })
    }

    fn start_extract(
        &mut self,
        archive_path: PathBuf,
        target: ExtractTarget,
        selected_entries: Vec<String>,
        overwrite: bool,
    ) {
        self.cancel = CancelToken::new();
        let cancel = self.cancel.clone();
        let shared = self.shared.clone();
        let lang = self.lang;
        let password = (!self.archive_password.is_empty()).then(|| self.archive_password.clone());
        {
            let mut s = shared.lock().unwrap();
            s.busy = true;
            s.done = false;
            s.had_error = false;
            s.progress_pct = 0.0;
            s.current_file.clear();
            let name = archive_path.file_name().unwrap_or_default().to_string_lossy();
            s.status = i18n::fmt_extracting(lang, &name);
        }
        thread::spawn(move || {
            let tracker = Self::make_tracker("extract", shared.clone());
            let opts = ExtractOptions {
                archive_path,
                target,
                password,
                selected_entries,
                overwrite,
            };
            let res = extract_archive(&opts, 0, &tracker, &cancel).map_err(|e| e.to_string());
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.done = true;
            s.had_error = res.is_err();
            if res.is_ok() {
                s.progress_pct = 100.0;
            }
            s.status = match &res {
                Ok(sum) => i18n::fmt_extracted(
                    lang,
                    sum.files_processed,
                    &fmt_bytes(sum.bytes_processed),
                    sum.elapsed_ms as f64 / 1000.0,
                ),
                Err(err) => err.clone(),
            };
            s.result = Some(OpResult::Extract(res));
        });
    }

    fn settings_file() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            return std::env::var_os("LOCALAPPDATA")
                .map(|b| PathBuf::from(b).join("RustyRAR").join("native_settings.json"));
        }
        #[cfg(not(windows))]
        {
            if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
                return Some(PathBuf::from(xdg).join("rustyrar").join("native_settings.json"));
            }
            return std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(".config").join("rustyrar").join("native_settings.json"));
        }
    }

    fn load_settings() -> (Option<String>, Option<Language>) {
        let Some(p) = Self::settings_file() else {
            return (None, None);
        };
        let Ok(txt) = std::fs::read_to_string(p) else {
            return (None, None);
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else {
            return (None, None);
        };
        let rar = v
            .get("rar_exe_path")
            .and_then(|s| s.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_owned());
        let lang = v
            .get("language")
            .and_then(|s| s.as_str())
            .and_then(Language::from_code);
        (rar, lang)
    }

    fn save_setting_key(key: &str, value: &str) -> Result<(), String> {
        let p = Self::settings_file().ok_or_else(|| "Unable to resolve settings path.".to_owned())?;
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings directory: {e}"))?;
        }
        let mut obj = match std::fs::read_to_string(&p) {
            Ok(txt) => {
                let parsed: serde_json::Value = serde_json::from_str(&txt)
                    .map_err(|e| format!("Invalid settings file JSON: {e}"))?;
                parsed
                    .as_object()
                    .cloned()
                    .ok_or_else(|| "Settings file root must be a JSON object.".to_owned())?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::Map::new(),
            Err(e) => return Err(format!("Failed to read settings file: {e}")),
        };
        obj.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        let serialized = serde_json::to_string_pretty(&serde_json::Value::Object(obj))
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = p.with_file_name(format!(
            "native_settings.{}.{}.tmp",
            std::process::id(),
            nanos
        ));
        std::fs::write(&tmp, serialized)
            .map_err(|e| format!("Failed to write settings file: {e}"))?;
        if let Err(e) = std::fs::rename(&tmp, &p) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("Failed to replace settings file: {e}"));
        }
        Ok(())
    }

    fn save_setting(&mut self, key: &str, value: &str) {
        match Self::save_setting_key(key, value) {
            Ok(()) => self.settings_error = None,
            Err(e) => self.settings_error = Some(e),
        }
    }

    fn set_language(&mut self, lang: Language) {
        self.lang = lang;
        self.save_setting("language", lang.code());
        #[cfg(windows)]
        {
            self.ctx_menu_enabled = context_menu::status().enabled;
            if let Err(e) = context_menu::update_labels_if_enabled(self.lang) {
                self.settings_error = Some(e);
            }
        }
    }

    fn detect_rar_exe() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            for cand in [
                r"C:\Program Files\WinRAR\Rar.exe",
                r"C:\Program Files (x86)\WinRAR\Rar.exe",
            ] {
                let p = PathBuf::from(cand);
                if p.is_file() {
                    return Some(p);
                }
            }
            use std::os::windows::process::CommandExt;
            if let Ok(out) = std::process::Command::new("where.exe")
                .arg("rar.exe")
                .creation_flags(0x0800_0000)
                .output()
            {
                if out.status.success() {
                    if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                        let p = PathBuf::from(line.trim());
                        if p.is_file() {
                            return Some(p);
                        }
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            if let Ok(out) = std::process::Command::new("which").arg("rar").output() {
                if out.status.success() {
                    if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                        let p = PathBuf::from(line.trim());
                        if p.is_file() {
                            return Some(p);
                        }
                    }
                }
            }
        }
        None
    }

    fn create_rar_external(
        rar_exe: &std::path::Path,
        inputs: &[PathBuf],
        output_path: &std::path::Path,
        level: CompressionLevel,
        password: Option<&str>,
    ) -> Result<OperationSummary, String> {
        let started = std::time::Instant::now();
        let m_flag = match level {
            CompressionLevel::Store => "-m0",
            CompressionLevel::Fast => "-m1",
            CompressionLevel::Normal => "-m3",
            CompressionLevel::Maximum => "-m5",
        };
        let mut cmd = std::process::Command::new(rar_exe);
        cmd.args(["a", "-r", "-ep1", "-y", m_flag]);
        if let Some(pw) = password.filter(|s| !s.is_empty()) {
            cmd.arg(format!("-p{pw}"));
        }
        cmd.arg(output_path);
        for inp in inputs {
            cmd.arg(inp);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("Failed to launch Rar.exe: {e}"))?;
        if !out.status.success() {
            let err_txt = String::from_utf8_lossy(&out.stderr);
            let std_txt = String::from_utf8_lossy(&out.stdout);
            let detail = if !err_txt.trim().is_empty() {
                err_txt.trim()
            } else {
                std_txt.trim()
            };
            return Err(format!(
                "Rar.exe failed (exit {}): {}",
                out.status.code().unwrap_or(-1),
                detail.lines().last().unwrap_or("unknown error")
            ));
        }
        let bytes = std::fs::metadata(output_path).map(|m| m.len()).unwrap_or(0);
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let secs = (elapsed_ms as f64 / 1000.0).max(0.001);
        Ok(OperationSummary {
            output_path: output_path.to_path_buf(),
            format: ArchiveFormat::Rar,
            files_processed: inputs.len() as u64,
            bytes_processed: bytes,
            elapsed_ms,
            average_speed_mb_s: (bytes as f64 / (1024.0 * 1024.0)) / secs,
        })
    }

    fn start_create_direct(
        &mut self,
        inputs: Vec<PathBuf>,
        output_path: PathBuf,
        format: ArchiveFormat,
        level: CompressionLevel,
        password: Option<String>,
    ) {
        self.cancel = CancelToken::new();
        let cancel = self.cancel.clone();
        let shared = self.shared.clone();
        let lang = self.lang;
        let rar_exe = (!self.rar_exe_path.trim().is_empty())
            .then(|| PathBuf::from(self.rar_exe_path.trim()));
        {
            let mut s = shared.lock().unwrap();
            s.busy = true;
            s.done = false;
            s.had_error = false;
            s.progress_pct = 0.0;
            s.current_file.clear();
            let name = output_path.file_name().unwrap_or_default().to_string_lossy();
            s.status = i18n::fmt_creating(lang, &name);
        }
        thread::spawn(move || {
            let res = if format == ArchiveFormat::Rar {
                match rar_exe {
                    Some(exe) if exe.is_file() => Self::create_rar_external(
                        &exe,
                        &inputs,
                        &output_path,
                        level,
                        password.as_deref(),
                    ),
                    _ => Err(tr(lang).rar_not_configured_err.to_owned()),
                }
            } else {
                let tracker = Self::make_tracker("create", shared.clone());
                let opts = CreateOptions {
                    inputs,
                    output_path,
                    format,
                    level,
                    password,
                    threads: 0,
                };
                create_archive(&opts, &tracker, &cancel).map_err(|e| e.to_string())
            };
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.done = true;
            s.had_error = res.is_err();
            if res.is_ok() {
                s.progress_pct = 100.0;
            }
            s.status = match &res {
                Ok(sum) => {
                    let name = sum.output_path.file_name().unwrap_or_default().to_string_lossy();
                    i18n::fmt_created_full(
                        lang,
                        &name,
                        sum.files_processed,
                        &fmt_bytes(sum.bytes_processed),
                        sum.elapsed_ms as f64 / 1000.0,
                    )
                }
                Err(err) => err.clone(),
            };
            s.result = Some(OpResult::Create(res));
        });
    }

    fn start_test(&mut self, archive_path: PathBuf) {
        self.cancel = CancelToken::new();
        let cancel = self.cancel.clone();
        let shared = self.shared.clone();
        let password = (!self.archive_password.is_empty()).then(|| self.archive_password.clone());
        {
            let mut s = shared.lock().unwrap();
            s.busy = true;
            s.progress_pct = 0.0;
            s.current_file.clear();
            s.status = tr(self.lang).status_testing.into();
        }
        thread::spawn(move || {
            let tracker = Self::make_tracker("test", shared.clone());
            let res = test_archive(&archive_path, password.as_deref(), &tracker, &cancel)
                .map_err(|e| e.to_string());
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.result = Some(OpResult::Test(res));
        });
    }

    #[cfg(windows)]
    fn trigger_update_check(&mut self, ctx: egui::Context) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_error = None;
        let shared = self.shared.clone();
        thread::spawn(move || {
            let res = updater::check_for_update();
            let mut s = shared.lock().unwrap();
            s.result = Some(OpResult::Update(res));
            ctx.request_repaint();
        });
    }

    fn poll_shared(&mut self) {
        let taken = {
            let mut s = self.shared.lock().unwrap();
            s.result.take()
        };
        if let Some(res) = taken {
            match res {
                OpResult::Extract(Ok(sum)) => {
                    self.toast = Some(i18n::fmt_extracted(
                        self.lang,
                        sum.files_processed,
                        &fmt_bytes(sum.bytes_processed),
                        sum.elapsed_ms as f64 / 1000.0,
                    ));
                    self.last_error = None;
                }
                OpResult::Extract(Err(e)) => self.last_error = Some(e),
                OpResult::Create(Ok(sum)) => {
                    let name = sum.output_path.file_name().unwrap_or_default().to_string_lossy();
                    self.toast = Some(i18n::fmt_created_short(
                        self.lang,
                        &name,
                        &fmt_bytes(sum.bytes_processed),
                    ));
                    self.show_create = false;
                    self.open_archive(sum.output_path);
                }
                OpResult::Create(Err(e)) => self.last_error = Some(e),
                OpResult::Test(Ok(sum)) => {
                    self.toast = Some(i18n::fmt_integrity_ok(
                        self.lang,
                        sum.files_tested,
                        &fmt_bytes(sum.bytes_verified),
                    ));
                    self.last_error = None;
                }
                OpResult::Test(Err(e)) => self.last_error = Some(e),
                #[cfg(windows)]
                OpResult::Update(Ok(info)) => {
                    self.update_checking = false;
                    self.update_available_dot = info.update_available;
                    self.update_info = Some(info);
                }
                #[cfg(windows)]
                OpResult::Update(Err(e)) => {
                    self.update_checking = false;
                    self.update_error = Some(e);
                }
            }
        }
    }

    fn draw_quick_mode(&mut self, ctx: &egui::Context) {
        let s = tr(self.lang);
        let (busy, status, done, had_error, pct, cur_file) = {
            let s = self.shared.lock().unwrap();
            (s.busy, s.status.clone(), s.done, s.had_error, s.progress_pct, s.current_file.clone())
        };
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(14.0);
                ui.heading(
                    RichText::new(if matches!(self.mode, LaunchMode::QuickCreate { .. }) {
                        s.quick_creating
                    } else {
                        s.quick_extracting
                    })
                    .size(18.0)
                    .strong(),
                );
                ui.add_space(8.0);
                ui.label(RichText::new(status).color(if had_error {
                    Color32::from_rgb(248, 113, 113)
                } else {
                    Color32::GRAY
                }));
                ui.add_space(12.0);
                let frac = (pct / 100.0).clamp(0.0, 1.0);
                ui.add(
                    egui::ProgressBar::new(if done && !had_error { 1.0 } else { frac })
                        .desired_width(400.0)
                        .fill(ACCENT)
                        .show_percentage(),
                );
                if !cur_file.is_empty() && busy {
                    ui.add_space(4.0);
                    ui.label(RichText::new(cur_file).small().weak());
                }
                ui.add_space(14.0);
                if busy {
                    if ui.button(s.btn_cancel).clicked() {
                        self.cancel.cancel();
                    }
                } else if ui.button(s.btn_close).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
        if busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    fn smart_extract_target(listing: &ArchiveListing) -> ExtractTarget {
        let mut top = std::collections::HashSet::new();
        for e in &listing.entries {
            let clean = e.path.trim_start_matches(['/', '\\']);
            if let Some(first) = clean.split(['/', '\\']).find(|s| !s.is_empty()) {
                top.insert(first.to_owned());
            }
        }
        if top.len() <= 1 {
            ExtractTarget::Here
        } else {
            ExtractTarget::ToFolder
        }
    }

    fn toolbar_btn(ui: &mut egui::Ui, label: &str, glyph: &str, glyph_color: Color32, enabled: bool) -> bool {
        let width = (label.chars().count() as f32 * 6.5 + 14.0).max(66.0);
        let desired = Vec2::new(width, 56.0);
        let (rect, resp) = ui.allocate_exact_size(
            desired,
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        let bg = if enabled && resp.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if enabled && resp.hovered() {
            Stroke::new(1.0_f32, ACCENT)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(rect, Rounding::same(4.0), bg, stroke);
        let gcol = if enabled { glyph_color } else { Color32::from_gray(110) };
        let tcol = if enabled { ui.visuals().text_color() } else { Color32::from_gray(110) };
        ui.painter().text(
            rect.center_top() + Vec2::new(0.0, 20.0),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(20.0),
            gcol,
        );
        ui.painter().text(
            rect.center_bottom() - Vec2::new(0.0, 11.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.5),
            tcol,
        );
        enabled && resp.clicked()
    }

    fn draw_main_ui(&mut self, ctx: &egui::Context) {
        let s = tr(self.lang);
        let busy = self.shared.lock().unwrap().busy;
        let has_listing = self.listing.is_some();
        let dark = self.theme == ThemeMode::Dark;
        let chrome_bg = if dark {
            Color32::from_rgb(24, 24, 28)
        } else {
            Color32::from_rgb(246, 246, 246)
        };
        let border_col = if dark {
            Color32::from_rgb(48, 50, 56)
        } else {
            Color32::from_rgb(212, 212, 216)
        };

        // 1. Classic WinRAR Menu Bar
        egui::TopBottomPanel::top("menu_bar")
            .frame(Frame::none().fill(chrome_bg).inner_margin(Margin::symmetric(6.0, 2.0)))
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button(s.menu_file, |ui| {
                        if ui.button(s.menu_open_archive).clicked() {
                            ui.close_menu();
                            if let Some(p) = dialogs::open_archive_dialog(self.lang) {
                                self.open_archive(p);
                            }
                        }
                        if ui.button(s.menu_create_archive).clicked() {
                            ui.close_menu();
                            self.show_create = true;
                        }
                        ui.separator();
                        if ui.button(s.menu_exit).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button(s.menu_commands, |ui| {
                        if ui.add_enabled(has_listing && !busy, egui::Button::new(s.menu_extract_here)).clicked() {
                            ui.close_menu();
                            if let Some(l) = self.listing.clone() {
                                self.start_extract(l.archive_path, ExtractTarget::Here, Vec::new(), true);
                            }
                        }
                        if ui.add_enabled(has_listing && !busy, egui::Button::new(s.menu_extract_to_folder)).clicked() {
                            ui.close_menu();
                            if let Some(l) = self.listing.clone() {
                                self.start_extract(l.archive_path, ExtractTarget::ToFolder, Vec::new(), true);
                            }
                        }
                        if ui.add_enabled(has_listing && !busy, egui::Button::new(s.menu_smart_extract)).clicked() {
                            ui.close_menu();
                            if let Some(l) = self.listing.clone() {
                                let tgt = Self::smart_extract_target(&l);
                                self.start_extract(l.archive_path, tgt, Vec::new(), true);
                            }
                        }
                        if ui.add_enabled(has_listing && !busy, egui::Button::new(s.menu_extract_to)).clicked() {
                            ui.close_menu();
                            if let Some(l) = self.listing.clone() {
                                if let Some(dir) = dialogs::pick_folder_dialog(s.dlg_pick_extract_folder) {
                                    self.start_extract(l.archive_path, ExtractTarget::Custom(dir), Vec::new(), true);
                                }
                            }
                        }
                        ui.separator();
                        if ui.add_enabled(has_listing && !busy, egui::Button::new(s.menu_test_archive)).clicked() {
                            ui.close_menu();
                            if let Some(l) = self.listing.clone() {
                                self.start_test(l.archive_path);
                            }
                        }
                    });
                    ui.menu_button(s.menu_tools, |ui| {
                        if ui.button(s.menu_clear_view).clicked() {
                            ui.close_menu();
                            self.listing = None;
                            self.filter.clear();
                        }
                    });
                    ui.menu_button(s.menu_options, |ui| {
                        if ui.button(s.menu_settings).clicked() {
                            ui.close_menu();
                            self.show_settings = true;
                        }
                        ui.separator();
                        ui.menu_button(s.menu_language, |ui| {
                            if ui.selectable_label(self.lang == Language::En, "English").clicked() {
                                self.set_language(Language::En);
                                ui.close_menu();
                            }
                            if ui.selectable_label(self.lang == Language::Es, "Español").clicked() {
                                self.set_language(Language::Es);
                                ui.close_menu();
                            }
                        });
                        ui.separator();
                        if ui.selectable_label(self.theme == ThemeMode::Light, s.menu_theme_light).clicked() {
                            self.theme = ThemeMode::Light;
                            ui.close_menu();
                        }
                        if ui.selectable_label(self.theme == ThemeMode::Dark, s.menu_theme_dark).clicked() {
                            self.theme = ThemeMode::Dark;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(s.menu_help, |ui| {
                        if ui.button(s.menu_github_repo).clicked() {
                            ui.close_menu();
                            ctx.open_url(egui::OpenUrl::new_tab("https://github.com/Sujalx77/Rustyrar"));
                        }
                        ui.label(RichText::new(format!("RustyRAR v{APP_VERSION} {}", s.menu_about_by)).small().weak());
                    });
                });
            });

        // 2. Classic WinRAR Big Icon Toolbar
        egui::TopBottomPanel::top("toolbar")
            .frame(
                Frame::none()
                    .fill(chrome_bg)
                    .stroke(Stroke::new(1.0_f32, border_col))
                    .inner_margin(Margin::symmetric(8.0, 4.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if Self::toolbar_btn(ui, s.tb_add, "➕", ACCENT, !busy) {
                        self.show_create = true;
                    }
                    if Self::toolbar_btn(ui, s.tb_open, "📂", Color32::from_rgb(234, 179, 8), !busy) {
                        if let Some(p) = dialogs::open_archive_dialog(self.lang) {
                            self.open_archive(p);
                        }
                    }
                    ui.separator();
                    if Self::toolbar_btn(ui, s.tb_extract_to, "📤", Color32::from_rgb(59, 130, 246), has_listing && !busy) {
                        if let Some(l) = self.listing.clone() {
                            if let Some(dir) = dialogs::pick_folder_dialog(s.dlg_pick_extract_folder) {
                                self.start_extract(l.archive_path, ExtractTarget::Custom(dir), Vec::new(), true);
                            }
                        }
                    }
                    if Self::toolbar_btn(ui, s.tb_smart, "⚡", Color32::from_rgb(34, 197, 94), has_listing && !busy) {
                        if let Some(l) = self.listing.clone() {
                            let tgt = Self::smart_extract_target(&l);
                            let mode_lbl = match tgt {
                                ExtractTarget::Here => s.smart_here,
                                ExtractTarget::ToFolder => s.smart_to_folder,
                                ExtractTarget::Custom(_) => s.smart_custom,
                            };
                            self.toast = Some(i18n::fmt_smart_toast(self.lang, mode_lbl));
                            self.start_extract(l.archive_path, tgt, Vec::new(), true);
                        }
                    }
                    if Self::toolbar_btn(ui, s.tb_test, "✔", Color32::from_rgb(16, 185, 129), has_listing && !busy) {
                        if let Some(l) = self.listing.clone() {
                            self.start_test(l.archive_path);
                        }
                    }
                    ui.separator();
                    if Self::toolbar_btn(ui, s.tb_find, "🔍", Color32::from_rgb(96, 165, 250), has_listing) {
                        // Focus stays on filter box in address bar
                        self.toast = Some(s.find_toast.into());
                    }
                    if Self::toolbar_btn(ui, s.tb_info, "ℹ", Color32::from_rgb(56, 189, 248), true) {
                        self.show_settings = true;
                    }
                    #[cfg(not(windows))]
                    let set_lbl = s.tb_settings;
                    #[cfg(windows)]
                    let set_lbl = if self.update_available_dot { s.tb_settings_update } else { s.tb_settings };
                    if Self::toolbar_btn(ui, set_lbl, "⚙", Color32::from_rgb(156, 163, 175), true) {
                        self.show_settings = true;
                    }
                });
            });

        // 3. Classic Address Bar Row
        egui::TopBottomPanel::top("addr_bar")
            .frame(
                Frame::none()
                    .fill(chrome_bg)
                    .stroke(Stroke::new(1.0_f32, border_col))
                    .inner_margin(Margin::symmetric(8.0, 4.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.image((tex.id(), Vec2::splat(20.0)));
                    }
                    let mut path_txt = self
                        .listing
                        .as_ref()
                        .map(|l| l.archive_path.to_string_lossy().into_owned())
                        .unwrap_or_else(|| s.addr_placeholder.to_owned());
                    let filter_w = 190.0;
                    let addr_w = (ui.available_width() - filter_w - 22.0).max(160.0);
                    ui.add_enabled(
                        false,
                        egui::TextEdit::singleline(&mut path_txt).desired_width(addr_w),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.filter)
                            .desired_width(filter_w)
                            .hint_text(s.filter_hint),
                    );
                });
            });

        // 4. Classic Bottom Status Bar
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::none()
                    .fill(chrome_bg)
                    .stroke(Stroke::new(1.0_f32, border_col))
                    .inner_margin(Margin::symmetric(10.0, 4.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if busy {
                        let (pct, cur_file) = {
                            let s = self.shared.lock().unwrap();
                            (s.progress_pct, s.current_file.clone())
                        };
                        let frac = (pct / 100.0).clamp(0.0, 1.0);
                        ui.add(
                            egui::ProgressBar::new(frac)
                                .desired_width(220.0)
                                .fill(ACCENT)
                                .show_percentage(),
                        );
                        ui.label(cur_file);
                        if ui.button(s.btn_cancel).clicked() {
                            self.cancel.cancel();
                        }
                        ctx.request_repaint_after(std::time::Duration::from_millis(60));
                    } else if let Some(err) = self.last_error.as_deref().or(self.settings_error.as_deref()) {
                        ui.label(RichText::new(err).color(Color32::from_rgb(248, 113, 113)).small());
                    } else if let Some(msg) = &self.toast {
                        ui.label(RichText::new(msg).color(Color32::from_rgb(34, 197, 94)).small());
                    } else if let Some(l) = &self.listing {
                        ui.label(
                            RichText::new(i18n::fmt_status_summary(
                                self.lang,
                                l.folder_count,
                                l.entry_count,
                                &fmt_bytes(l.total_uncompressed),
                                &fmt_bytes(l.archive_size),
                                &l.format_label,
                            ))
                            .small(),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!("RustyRAR v{APP_VERSION}  •  ZIP / RAR / 7Z / TAR / ZST  •  {}", s.status_zero_webview))
                                .small()
                                .weak(),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("Made by Sujal🌸").small().weak());
                    });
                });
            });

        // Handle drag-and-drop archive opening
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(first) = dropped.first() {
            self.open_archive(first.clone());
        }

        // 5. Classic Tight File List Table
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(listing) = self.listing.clone() {
                let filter_lower = self.filter.trim().to_lowercase();
                let entries: Vec<&ArchiveEntry> = listing
                    .entries
                    .iter()
                    .filter(|e| {
                        filter_lower.is_empty() || e.path.to_lowercase().contains(&filter_lower)
                    })
                    .collect();

                ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                    egui::Grid::new("entries_grid")
                        .num_columns(7)
                        .striped(true)
                        .spacing([18.0, 3.0])
                        .min_col_width(68.0)
                        .show(ui, |ui| {
                            ui.strong(s.col_name);
                            ui.strong(s.col_size);
                            ui.strong(s.col_type);
                            ui.strong(s.col_packed);
                            ui.strong(s.col_ratio);
                            ui.strong(s.col_modified);
                            ui.strong(s.col_method);
                            ui.end_row();

                            for e in entries.iter().take(3000) {
                                let icon = if e.is_dir { "📁 " } else { "📄 " };
                                let lock = if e.encrypted { " 🔒" } else { "" };
                                ui.label(format!("{icon}{}{lock}", e.path));
                                ui.label(if e.is_dir {
                                    "".into()
                                } else {
                                    fmt_bytes(e.size)
                                });
                                let ext_type = if e.is_dir {
                                    s.type_folder.to_owned()
                                } else {
                                    e.name
                                        .rsplit_once('.')
                                        .map(|(_, ext)| i18n::fmt_ext_file(self.lang, &ext.to_ascii_uppercase()))
                                        .unwrap_or_else(|| s.type_file.to_owned())
                                };
                                ui.label(ext_type);
                                ui.label(
                                    e.compressed_size
                                        .map(fmt_bytes)
                                        .unwrap_or_else(|| "".into()),
                                );
                                ui.label(
                                    e.ratio
                                        .map(|r| format!("{r:.1}%"))
                                        .unwrap_or_else(|| "".into()),
                                );
                                ui.label(
                                    e.modified
                                        .as_deref()
                                        .map(|m| m.chars().take(16).collect::<String>().replace('T', " "))
                                        .unwrap_or_else(|| "".into()),
                                );
                                ui.label(e.method.as_deref().unwrap_or(""));
                                ui.end_row();
                            }
                        });
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(120.0);
                    if let Some(tex) = &self.logo_tex {
                        ui.image((tex.id(), Vec2::splat(96.0)));
                    }
                    ui.add_space(14.0);
                    ui.heading(RichText::new(s.empty_title).size(22.0).strong());
                    ui.add_space(6.0);
                    ui.label(RichText::new(s.empty_subtitle).weak());
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.add_space(ui.available_width() / 2.0 - 115.0);
                        if ui.button(s.btn_open_archive).clicked() {
                            if let Some(p) = dialogs::open_archive_dialog(self.lang) {
                                self.open_archive(p);
                            }
                        }
                        if ui.button(s.btn_create_archive).clicked() {
                            self.show_create = true;
                        }
                    });
                });
            }
        });

        // Create Archive modal
        if self.show_create {
            let mut open = self.show_create;
            egui::Window::new(s.create_window_title)
                .id(egui::Id::new("create_archive_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(s.btn_add_files).clicked() {
                            self.create_inputs.extend(dialogs::pick_files_dialog(self.lang));
                        }
                        if ui.button(s.btn_add_folder).clicked() {
                            if let Some(d) = dialogs::pick_folder_dialog(s.dlg_pick_compress_folder) {
                                self.create_inputs.push(d);
                            }
                        }
                        if ui.button(s.btn_clear).clicked() {
                            self.create_inputs.clear();
                        }
                    });
                    ui.add_space(6.0);
                    Frame::none()
                        .rounding(Rounding::same(6.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_gray(70)))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            if self.create_inputs.is_empty() {
                                ui.label(RichText::new(s.create_no_inputs).weak());
                            } else {
                                ScrollArea::vertical().max_height(130.0).show(ui, |ui| {
                                    for p in &self.create_inputs {
                                        ui.label(p.to_string_lossy());
                                    }
                                });
                            }
                        });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(s.lbl_format);
                        for fmt in [
                            ArchiveFormat::Zip,
                            ArchiveFormat::SevenZ,
                            ArchiveFormat::Rar,
                            ArchiveFormat::TarGz,
                            ArchiveFormat::Tar,
                            ArchiveFormat::Zst,
                        ] {
                            ui.selectable_value(&mut self.create_format, fmt, fmt.label());
                        }
                    });
                    let rar_ready = !self.rar_exe_path.trim().is_empty()
                        && std::path::Path::new(self.rar_exe_path.trim()).is_file();
                    if self.create_format == ArchiveFormat::Rar {
                        if rar_ready {
                            ui.label(
                                RichText::new(format!("{} {}", s.rar_using_prefix, self.rar_exe_path.trim()))
                                    .small()
                                    .color(Color32::from_rgb(89, 195, 123)),
                            );
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(s.rar_requires_notice)
                                        .small()
                                        .color(Color32::from_rgb(245, 158, 11)),
                                );
                                if ui.small_button(s.btn_configure_settings).clicked() {
                                    self.show_settings = true;
                                }
                            });
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(s.lbl_compression);
                        ui.selectable_value(&mut self.create_level, CompressionLevel::Store, s.level_store);
                        ui.selectable_value(&mut self.create_level, CompressionLevel::Fast, s.level_fast);
                        ui.selectable_value(&mut self.create_level, CompressionLevel::Normal, s.level_normal);
                        ui.selectable_value(&mut self.create_level, CompressionLevel::Maximum, s.level_max);
                    });
                    if self.create_format.supports_encryption() || self.create_format == ArchiveFormat::Rar {
                        ui.horizontal(|ui| {
                            ui.label(s.lbl_password_opt);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.create_password)
                                    .password(true)
                                    .desired_width(220.0),
                            );
                        });
                    }
                    ui.add_space(12.0);
                    let can_go = !self.create_inputs.is_empty()
                        && !busy
                        && (self.create_format != ArchiveFormat::Rar || rar_ready);
                    if ui
                        .add_enabled(
                            can_go,
                            egui::Button::new(RichText::new(s.btn_create_archive).color(Color32::WHITE))
                                .fill(ACCENT),
                        )
                        .clicked()
                    {
                        let ext = self.create_format.extension();
                        let stem = self
                            .create_inputs
                            .first()
                            .and_then(|p| p.file_stem())
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "archive".into());
                        let default_name = format!("{stem}.{ext}");
                        if let Some(out) = dialogs::save_archive_dialog(&default_name, ext, self.lang) {
                            let pw = (!self.create_password.is_empty())
                                .then(|| self.create_password.clone());
                            let inputs = self.create_inputs.clone();
                            self.start_create_direct(inputs, out, self.create_format, self.create_level, pw);
                        }
                    }
                });
            self.show_create = open;
        }

        // Settings modal
        if self.show_settings {
            let mut open = self.show_settings;
            egui::Window::new(s.settings_window_title)
                .id(egui::Id::new("settings_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(440.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(s.lbl_language);
                        if ui.selectable_label(self.lang == Language::En, "English").clicked() {
                            self.set_language(Language::En);
                        }
                        if ui.selectable_label(self.lang == Language::Es, "Español").clicked() {
                            self.set_language(Language::Es);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(s.lbl_color_theme);
                        ui.selectable_value(&mut self.theme, ThemeMode::Dark, s.theme_dark);
                        ui.selectable_value(&mut self.theme, ThemeMode::Light, s.theme_light);
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.strong(s.rar_section_title);
                    ui.label(RichText::new(s.rar_section_desc).small().weak());
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut self.rar_exe_path)
                                    .desired_width(260.0)
                                    .hint_text(r"C:\Program Files\WinRAR\Rar.exe"),
                            )
                            .changed()
                        {
                            let path = self.rar_exe_path.trim().to_owned();
                            self.save_setting("rar_exe_path", &path);
                        }
                        if ui.button(s.btn_browse).clicked() {
                            if let Some(p) = dialogs::pick_rar_exe_dialog(self.lang) {
                                self.rar_exe_path = p.to_string_lossy().into_owned();
                                let path = self.rar_exe_path.trim().to_owned();
                                self.save_setting("rar_exe_path", &path);
                            }
                        }
                        if ui.button(s.btn_autodetect).clicked() {
                            if let Some(p) = Self::detect_rar_exe() {
                                self.rar_exe_path = p.to_string_lossy().into_owned();
                                let path = self.rar_exe_path.trim().to_owned();
                                self.save_setting("rar_exe_path", &path);
                                self.toast = Some(i18n::fmt_found_rar(self.lang, &self.rar_exe_path));
                            } else {
                                self.last_error = Some(s.rar_not_found_err.to_owned());
                            }
                        }
                    });
                    let rar_ok = !self.rar_exe_path.trim().is_empty()
                        && std::path::Path::new(self.rar_exe_path.trim()).is_file();
                    ui.label(
                        RichText::new(if rar_ok {
                            s.rar_status_found
                        } else {
                            s.rar_status_missing
                        })
                        .small()
                        .color(if rar_ok {
                            Color32::from_rgb(89, 195, 123)
                        } else {
                            Color32::GRAY
                        }),
                    );
                    ui.separator();
                    #[cfg(windows)]
                    {
                        let mut enabled = self.ctx_menu_enabled;
                        if ui
                            .checkbox(&mut enabled, s.ctx_menu_checkbox)
                            .changed()
                        {
                            match context_menu::set_enabled(enabled, self.lang) {
                                Ok(st) => self.ctx_menu_enabled = st.enabled,
                                Err(e) => self.last_error = Some(e),
                            }
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.strong(s.updates_title);
                            ui.label(RichText::new(i18n::fmt_current_version(self.lang, APP_VERSION)).weak());
                            if ui
                                .add_enabled(!self.update_checking, egui::Button::new(s.btn_check_now))
                                .clicked()
                            {
                                self.trigger_update_check(ctx.clone());
                            }
                        });
                        if self.update_checking {
                            ui.label(RichText::new(s.updates_checking).weak());
                        } else if let Some(err) = &self.update_error {
                            ui.label(RichText::new(err).color(Color32::from_rgb(248, 113, 113)).small());
                        } else if let Some(info) = self.update_info.clone() {
                            if info.update_available {
                                ui.label(
                                    RichText::new(i18n::fmt_new_version(self.lang, &info.latest_version))
                                        .color(ACCENT)
                                        .strong(),
                                );
                                if let (Some(url), Some(name)) = (info.installer_url, info.installer_name) {
                                    if ui.button(s.btn_download_install).clicked() {
                                        if let Err(e) = updater::download_and_launch_installer(&url, &name) {
                                            self.update_error = Some(e);
                                        } else {
                                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                        }
                                    }
                                }
                            } else {
                                ui.label(
                                    RichText::new(s.updates_latest)
                                        .color(Color32::from_rgb(89, 195, 123)),
                                );
                            }
                        }
                        ui.separator();
                    }
                    ui.horizontal(|ui| {
                        ui.label(s.about_prefix);
                        ui.hyperlink_to("github.com/Sujalx77/Rustyrar", GITHUB_URL);
                    });
                });
            self.show_settings = open;
        }
    }
}

impl eframe::App for RustyRarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        self.poll_shared();
        match self.mode {
            LaunchMode::QuickExtract { .. } | LaunchMode::QuickCreate { .. } => {
                self.draw_quick_mode(ctx);
            }
            LaunchMode::Normal(_) => {
                self.draw_main_ui(ctx);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let mode = parse_launch_mode();
    let is_quick = matches!(
        mode,
        LaunchMode::QuickExtract { .. } | LaunchMode::QuickCreate { .. }
    );
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_TITLE)
        .with_app_id("dev.rustyrar.app")
        .with_inner_size(if is_quick {
            [460.0, 175.0]
        } else {
            [1040.0, 680.0]
        })
        .with_min_inner_size(if is_quick {
            [400.0, 150.0]
        } else {
            [720.0, 460.0]
        });
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(RustyRarApp::new(cc, mode)))),
    )
}
