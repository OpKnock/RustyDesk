<p align="center">
  <img src="docs/assets/rustydesk-banner.png" alt="RustyDesk — a fast, low-memory file manager and desktop companion for Windows" width="100%">
</p>

<h1 align="center">RustyDesk</h1>

<p align="center">
  <b>A fast file manager for Windows that never waits on the disk</b>, built in Rust and derived from
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a> — rebranded, extended with an in-app
  AI assistant and WinRust's Task Manager, custom taskbar, Windows UI replacement and optimizer.
</p>

<p align="center">
  <a href="https://github.com/OpKnock/RustyDesk/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/OpKnock/RustyDesk?label=release&labelColor=232326&color=ff7a2f"></a>
  <img alt="Windows 10 and 11, x64" src="https://img.shields.io/badge/Windows_10%20%7C%2011-x64-3d3d44?labelColor=232326">
  <img alt="Rust 1.101" src="https://img.shields.io/badge/Rust-1.101-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/OpKnock/RustyDesk/releases/latest/download/rustydesk-win-Setup.exe"><img alt="Download RustyDesk for Windows" src="https://img.shields.io/badge/Download_RustyDesk-ff7a2f?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/OpKnock/RustyDesk/releases/latest/download/RustyDesk-Shell-Tools.exe"><img alt="Download Shell Tools (WinRust companion)" src="https://img.shields.io/badge/Download_Shell_Tools-232326?style=for-the-badge&logo=gnome&logoColor=white"></a>
</p>

> [!NOTE]
> The installers are **not code-signed**, so Windows SmartScreen may show a warning on first run
> ("More info → Run anyway"). Everything is built from this repository by GitHub Actions on every tag.
> Installed copies update themselves through Velopack from this repository's GitHub Releases.

## What is RustyDesk?

RustyDesk starts from everything RustyFiles does and carries it forward with its own look:

- **Instant folders** — a folder of 100,000 files opens in ~0.1 s; tabs, split panes, columns view, grid and gallery views, a miller-style tree and full keyboard/command-palette control.
- **Archives as folders** — ZIP, 7-Zip, RAR (own engine, ~10× faster than UnRAR), TAR and more open like ordinary directories, with create/extract in place.
- **Preview on Space** — images, video, audio, PDF, Office documents, Markdown, code, fonts, 3D and hex.
- **Search and indexing** — quick search, `Everything`-style NTFS search, tags and saved searches.
- **Fast file operations** — a native copy engine, undo, background queue, mass rename, duplicate finder, disk-usage treemap, links, permissions and integrity checks.
- **Built-in tools** — HyperDownload manager, HyperDrive cloud remotes (SMB, SFTP, FTP, S3, WebDAV, …), DirectLook system integration, Ferry local-network transfer, an add-ons store, an image editor, a built-in Git status view, file compare and workspace sessions.
- **Native Rust UI** — GPUI on Windows with Mica/acrylic glass, themes, dock and taskbar widgets, ~17× faster copy of 10,000 small files than File Explorer, and a small memory footprint.
- **Auto-update** — Velopack updates from GitHub Releases: stable and beta channels, delta or full packages, manual check in Settings → Updates.
- **RustyDesk AI** — an in-app assistant that can read the folder you're looking at and answer questions, summarise or draft names. See [RustyDesk AI](#rustydesk-ai).
- **Shell Tools (WinRust)** — a companion suite with a Rust Task Manager, a configurable custom taskbar, the Rust Explorer / ReShell interface replacement and a reversible Windows optimizer. See [Shell Tools](#shell-tools-winrust).

RustyDesk is designed for **minimum RAM use**: the file manager is one native process, heavy work runs off the UI thread, archive/cloud/preview features are loaded on demand where possible, and the WinRust shell components are an optional companion that only runs when you open it.

## Download

| File | What it is |
|---|---|
| [`rustydesk-win-Setup.exe`](https://github.com/OpKnock/RustyDesk/releases/latest/download/rustydesk-win-Setup.exe) | Per-user Windows x64 installer with automatic updates |
| [`rustydesk-win-Portable.zip`](https://github.com/OpKnock/RustyDesk/releases/latest/download/rustydesk-win-Portable.zip) | Portable copy, nothing installed |
| [`RustyDesk-Shell-Tools.exe`](https://github.com/OpKnock/RustyDesk/releases/latest/download/RustyDesk-Shell-Tools.exe) | WinRust Shell Tools companion (Task Manager, taskbar, UI replacement, optimizer) — also downloadable from the **Shell Tools** page inside RustyDesk |
| `releases.win.json`, `*-full.nupkg`, `*-delta.nupkg` | Velopack update feed and packages used by installed copies |

Windows 10/11 x64 is the supported target. The Linux and macOS crates of upstream RustyFiles remain in the tree, but RustyDesk releases are built and tested for Windows x64.

## RustyDesk AI

**RustyDesk AI** sits in the sidebar (sparkles icon) and opens as a page of its own. Type a question and press **Enter**; the reply appears in the chat. `/folder` toggles whether the current folder's listing is attached as context, `/clear` resets the conversation. The **Attach folder** button toggles the same context and the folder button on the right picks another folder.

It speaks the OpenAI-compatible `/chat/completions` API, so it works with OpenAI, OpenRouter, Groq, LM Studio, Ollama and similar servers. Configuration is read from the environment first and then from `%APPDATA%\rustydesk\ai.json`:

| Environment variable | `ai.json` key | Default |
|---|---|---|
| `RUSTYDESK_AI_BASE_URL` | `base_url` | `https://api.openai.com/v1` when an API key is set, otherwise `http://127.0.0.1:11434/v1` (Ollama) |
| `RUSTYDESK_AI_MODEL` | `model` | `gpt-4o-mini` for OpenAI, `llama3.2` otherwise |
| `RUSTYDESK_AI_API_KEY` (falls back to `OPENAI_API_KEY`) | `api_key` | none (Ollama needs none) |
| `RUSTYDESK_AI_SYSTEM` | `system` | a short RustyDesk assistant prompt |

Example `%APPDATA%\rustydesk\ai.json` for a local Ollama server:

```json
{ "base_url": "http://127.0.0.1:11434/v1", "model": "llama3.2" }
```

Requests go only to the provider you configure. Settings are re-read between turns, and network calls run on a background thread so the interface never blocks. No API key is bundled with RustyDesk.

## Shell Tools (WinRust)

The release workflow builds [WinRust](https://github.com/HuhDept/WinRust) from the vendored source in [`shell/winrust/`](shell/winrust/RUSTYDESK-NOTICE.md) (MIT OR Apache-2.0, Copyright © 2026 Lemxy) into `RustyDesk-Shell-Tools.exe`, WinRust's own installer with all plugins embedded. The **Shell Tools** page in RustyDesk's sidebar downloads that file to `%LOCALAPPDATA%\RustyDesk\shell-tools\` and opens it; it is the single entry point for the WinRust features merged into RustyDesk:

- **Task Manager** (`rtaskmgr-win32`) — processes, performance graphs, can take over `Ctrl+Shift+Esc`.
- **Topbar** (`topbar`) — the custom low-memory taskbar with thirteen styles, any edge or colour.
- **Windows UI replacement** (`rust-explorer`, `ReShell`, `rs-shell`) — Rust Explorer with tabs and fast NTFS search, ReShell and rs-shell as the shell.
- **Windows optimizer** (`debloat`, `purge`, `wintools`) — telemetry and bloat switches, app removal and tuning. Every value is saved before it is changed and restored on uninstall.

RustyDesk **never** changes Windows shell, taskbar or Explorer settings by itself. All changes are chosen, warned about and confirmed inside WinRust's installer window, which offers a restore point first and records what it changed so it can be undone.

## Build from source

Requirements: Windows 10/11 x64, Rust **1.101.0** (`rustup toolchain install 1.101.0`), the MSVC Build Tools with the Windows 10/11 SDK. The root workspace is the file manager; `shell/winrust` is a separate nested workspace and is never linked into `rustydesk.exe`.

```powershell
# RustyDesk (all release binaries)
cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher

# tests
cargo test --workspace --locked

# optional: the WinRust Shell Tools companion
powershell -ExecutionPolicy Bypass -File scripts\build-winrust.ps1
```

The app binary is `target\release\rustydesk.exe`; `scripts\build-winrust.ps1` writes `publish-shell\RustyDesk-Shell-Tools.exe`. Helper crates: `rf-core` (locations, history, settings), `rf-win` (Windows integration), `rf-ui` (tokens, icons, inputs, layout), `rf-archive`, `rf-player`, `rf-convert`, `rf-nearby` and the other members listed in `Cargo.toml`.

## Automatic updates

`crates/rf-app/src/installer.rs` uses Velopack with:

- repository `https://github.com/OpKnock/RustyDesk`,
- app id `velopack.rustydesk`,
- feed `releases.win.json` published on every tag by `.github/workflows/release.yml`.

Installed copies ask GitHub Releases for the newest non-prerelease tag (or newest any tag on the beta channel), pick the newest feed file, then download the delta package when it is smaller than the full one. Portable copies and copies not installed by Velopack run without updates. The first release after a fork replaces the repository URL; any older copy pointed elsewhere cannot update across repositories and needs one manual install.

## Upstream sync and rebranding

RustyDesk tracks both upstreams automatically:

- [`.github/workflows/upstream-sync.yml`](.github/workflows/upstream-sync.yml) runs daily and by hand.
- [`scripts/upstream_sync.py`](scripts/upstream_sync.py) merges `gelenmedya/rustyfiles` `main`, resolves conflicts that differ only by the rebrand (takes upstream's side and rebrands it), re-applies [`scripts/rebrand.py`](scripts/rebrand.py) to every touched file, runs `cargo check`, commits and pushes. Conflicts in files RustyDesk owns (the AI page, Shell Tools page, installer and workspace hooks) and compile failures abort cleanly, leave `main` untouched and open/update an issue.
- The same run refreshes `shell/winrust/` from `HuhDept/WinRust` `main` (keeping `RUSTYDESK-NOTICE.md`).
- `python scripts/rebrand.py --root .` can be run locally at any time; it is idempotent.

WinRust updates are picked up by the next release's `shell-tools` job; a failure there never blocks the RustyDesk release.

## Credits and license

- **RustyDesk** — Created and maintained by **Mehul Wagde (OpKnock)** — <https://github.com/OpKnock>.
- **RustyFiles** (upstream) — © 2026 Özer Güzel (gelenmedya), MIT — <https://github.com/gelenmedya/rustyfiles>. RustyDesk is a derivative; the original copyright notice is kept in [`LICENSE`](LICENSE).
- **WinRust** (Shell Tools companion) — © 2026 Lemxy and contributors, MIT OR Apache-2.0 — <https://github.com/HuhDept/WinRust>. Vendored in [`shell/winrust/`](shell/winrust/RUSTYDESK-NOTICE.md) and built as the optional Shell Tools companion.
- Fonts, icons and other third-party components are listed in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

The RustyDesk name, logo and assets live in `branding/` and are generated by `tools/branding/make_assets.py`. Third-party feature names (DirectLook, HyperGlass, HyperIsland, Ferry, HyperDownload) keep their original names.

Security reports: see [`SECURITY.md`](SECURITY.md) — please report privately through GitHub advisories.

> **Note on contributors:** This repository includes the full git history from RustyFiles (upstream), so the GitHub "Contributors" graph shows all 30+ RustyFiles contributors. RustyDesk-specific changes start from the rebrand commit; the project creator is Mehul Wagde (OpKnock).