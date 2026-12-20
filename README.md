# RustyRAR

Fast, lightweight, ad-free desktop file archiver and compression utility built in Rust with Tauri v2, React, TypeScript, Tailwind CSS, and GSAP, styled after [Arke](https://github.com/Koimsurai/Arke.git).

## Features
- **Formats:**
  - **Extract & Browse:** `.zip`, `.rar`, `.7z`, `.tar`, `.tar.gz` / `.tgz`, `.tar.zst` / `.tzst`, `.gz`, `.zst`
  - **Create:** `.zip`, `.7z`, `.tar.gz`, `.zst`, `.tar.zst`, `.tar`, `.gz`
- **Compression Levels:** Store, Fast, Normal, Maximum
- **Encryption:** AES-256 encryption for `.zip` and `.7z`, plus password prompts for encrypted `.zip`, `.7z`, and `.rar` archives
- **Multi-threading:** Parallel file scanning, Rayon worker pools for `.zip` creation/extraction, and native multi-threaded Zstandard encoding
- **Security:** Strict Zip-Slip path sanitization (`..`, drive letters, UNC paths, NUL bytes, Windows reserved device names, symlink containment checks)
- **Desktop UI (Arke-inspired):**
  - Fluent Light, Near-Black Dark, and Soft Gray themes with Rust Signal `#c2410c` / `#fb923c` accent
  - Archive Browser with folder hierarchy, packed sizes, compression ratio bars, and Quick Look Preview Pane (code/text, images, binary hex dump)
  - Drag-and-drop into window to open or compress, plus native OS drag-out to extract selected entries
  - Live floating Operation Center with current file, elapsed timer, MB/s speed, and instant **Cancel**
  - Safe per-user HKCU Windows Explorer context menu integration ("Compress with RustyRAR" / "Extract Here" / "Extract to Folder")

## Workspace Layout
- `crates/rustyrar-core` — Standalone Rust archive & security core library
- `crates/rustyrar-cli` — Standalone `rustyrar` CLI tool
- `desktop` — Tauri v2 + React + TypeScript + Tailwind + shadcn/ui + GSAP desktop application
- `design-system/rustyrar` & `docs/brand-guidelines.md` — Design tokens and brand spec
- `scripts/install-context-menu.ps1` & `scripts/uninstall-context-menu.ps1` — Reversible HKCU shell menu scripts

## CLI Usage
```powershell
cargo run -p rustyrar-cli -- list bundle.zip
cargo run -p rustyrar-cli -- create output.zip ./folder --level maximum --password "secret"
cargo run -p rustyrar-cli -- extract bundle.7z --to-folder
cargo run -p rustyrar-cli -- extract bundle.rar --here
cargo run -p rustyrar-cli -- test bundle.zip
```

## Desktop Development
```powershell
cd desktop
npm install
npm run build
cd ..
cargo test --workspace
```

## Author
- **Sujalx7** — [github.com/Sujalx77](https://github.com/Sujalx77)
