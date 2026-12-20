#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rustyrar_core::{
    CancelToken, CompressionLevel, CreateOptions, ExtractOptions, ExtractTarget, ProgressTracker,
    create_archive, detect_by_extension, extract_archive,
};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Support direct Explorer context menu actions when launched with subcommands:
    //   rustyrar-desktop.exe extract --here <archive>
    //   rustyrar-desktop.exe extract --to-folder <archive>
    //   rustyrar-desktop.exe create <output.zip> <input...>
    if args.len() >= 3 {
        match args[1].as_str() {
            "extract" => {
                let (target, archive) = if args[2] == "--here" && args.len() >= 4 {
                    (ExtractTarget::Here, PathBuf::from(&args[3]))
                } else if args[2] == "--to-folder" && args.len() >= 4 {
                    (ExtractTarget::ToFolder, PathBuf::from(&args[3]))
                } else {
                    (ExtractTarget::ToFolder, PathBuf::from(&args[2]))
                };
                let opts = ExtractOptions {
                    archive_path: archive,
                    target,
                    password: None,
                    selected_entries: Vec::new(),
                    overwrite: true,
                };
                let tracker = ProgressTracker::noop("extract");
                let cancel = CancelToken::new();
                if let Err(err) = extract_archive(&opts, 0, &tracker, &cancel) {
                    eprintln!("RustyRAR extract failed: {err}");
                    std::process::exit(1);
                }
                return;
            }
            "create" if args.len() >= 4 => {
                let output = PathBuf::from(&args[2]);
                let inputs: Vec<PathBuf> = args[3..].iter().map(PathBuf::from).collect();
                let format = detect_by_extension(&output).unwrap_or(rustyrar_core::ArchiveFormat::Zip);
                let opts = CreateOptions {
                    inputs,
                    output_path: output,
                    format,
                    level: CompressionLevel::Normal,
                    password: None,
                    threads: 0,
                };
                let tracker = ProgressTracker::noop("create");
                let cancel = CancelToken::new();
                if let Err(err) = create_archive(&opts, &tracker, &cancel) {
                    eprintln!("RustyRAR create failed: {err}");
                    std::process::exit(1);
                }
                return;
            }
            _ => {}
        }
    }

    let startup = args
        .get(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.exists());

    rustyrar_desktop::run(startup);
}
