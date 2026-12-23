use crate::i18n::{Language, tr};
use std::path::PathBuf;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn run_ps(script: &str) -> Option<String> {
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(windows)]
pub fn open_archive_dialog(lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    let title = s.dlg_open_archive_title.replace('\'', "''");
    let filter_lbl = s.dlg_supported_archives.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{title}'; \
         $d.Filter = '{filter_lbl} (*.zip;*.rar;*.7z;*.tar;*.gz;*.tgz;*.zst;*.tbz2)|*.zip;*.rar;*.7z;*.tar;*.gz;*.tgz;*.zst;*.tar.gz;*.tar.zst'; \
         if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write($d.FileName) }}"
    );
    run_ps(&script).map(PathBuf::from)
}

#[cfg(windows)]
pub fn pick_files_dialog(lang: Language) -> Vec<PathBuf> {
    let s = tr(lang);
    let title = s.dlg_pick_files_title.replace('\'', "''");
    let all_files = s.dlg_all_files.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{title}'; \
         $d.Multiselect = $true; \
         $d.Filter = '{all_files} (*.*)|*.*'; \
         if ($d.ShowDialog() -eq 'OK') {{ $d.FileNames -join \"`n\" | Write-Output }}"
    );
    run_ps(&script)
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).map(|l| PathBuf::from(l.trim())).collect())
        .unwrap_or_default()
}

#[cfg(windows)]
pub fn pick_folder_dialog(title: &str) -> Option<PathBuf> {
    let safe_title = title.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = '{safe_title}'; \
         if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write($d.SelectedPath) }}"
    );
    run_ps(&script).map(PathBuf::from)
}

#[cfg(windows)]
pub fn save_archive_dialog(default_name: &str, ext: &str, lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    let title = s.dlg_save_archive_title.replace('\'', "''");
    let archive_lbl = s.dlg_archive_filter.replace('\'', "''");
    let all_files = s.dlg_all_files.replace('\'', "''");
    let safe_name = default_name.replace('\'', "''");
    let safe_ext = ext.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.SaveFileDialog; \
         $d.Title = '{title}'; \
         $d.FileName = '{safe_name}'; \
         $d.Filter = '{archive_lbl} (*.{safe_ext})|*.{safe_ext}|{all_files} (*.*)|*.*'; \
         if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write($d.FileName) }}"
    );
    run_ps(&script).map(PathBuf::from)
}

#[cfg(windows)]
pub fn pick_rar_exe_dialog(lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    let title = s.dlg_pick_rar_win.replace('\'', "''");
    let all_files = s.dlg_all_files.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{title}'; \
         $d.Filter = 'RAR Encoder (Rar.exe)|Rar.exe;rar.exe|Executables (*.exe)|*.exe|{all_files} (*.*)|*.*'; \
         if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write($d.FileName) }}"
    );
    run_ps(&script).map(PathBuf::from)
}

#[cfg(target_os = "linux")]
pub fn open_archive_dialog(lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    rfd::FileDialog::new()
        .set_title(s.dlg_open_archive_title)
        .add_filter(s.dlg_supported_archives, &["zip", "rar", "7z", "tar", "gz", "tgz", "zst"])
        .add_filter(s.dlg_all_files, &["*"])
        .pick_file()
}

#[cfg(target_os = "linux")]
pub fn pick_files_dialog(lang: Language) -> Vec<PathBuf> {
    let s = tr(lang);
    rfd::FileDialog::new()
        .set_title(s.dlg_pick_files_title)
        .pick_files()
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
pub fn pick_folder_dialog(title: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(title).pick_folder()
}

#[cfg(target_os = "linux")]
pub fn save_archive_dialog(default_name: &str, ext: &str, lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    rfd::FileDialog::new()
        .set_title(s.dlg_save_archive_title)
        .set_file_name(default_name)
        .add_filter(s.dlg_archive_filter, &[ext])
        .save_file()
}

#[cfg(target_os = "linux")]
pub fn pick_rar_exe_dialog(lang: Language) -> Option<PathBuf> {
    let s = tr(lang);
    rfd::FileDialog::new()
        .set_title(s.dlg_pick_rar_linux)
        .pick_file()
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn open_archive_dialog(_lang: Language) -> Option<PathBuf> { None }
#[cfg(not(any(windows, target_os = "linux")))]
pub fn pick_files_dialog(_lang: Language) -> Vec<PathBuf> { Vec::new() }
#[cfg(not(any(windows, target_os = "linux")))]
pub fn pick_folder_dialog(_title: &str) -> Option<PathBuf> { None }
#[cfg(not(any(windows, target_os = "linux")))]
pub fn save_archive_dialog(_default_name: &str, _ext: &str, _lang: Language) -> Option<PathBuf> { None }
#[cfg(not(any(windows, target_os = "linux")))]
pub fn pick_rar_exe_dialog(_lang: Language) -> Option<PathBuf> { None }
