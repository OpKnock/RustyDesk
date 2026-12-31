# WinRust inside RustyDesk

This folder is a vendored copy of [HuhDept/WinRust](https://github.com/HuhDept/WinRust) at commit
`71cfb18461d1bda6ab9caa4afd0b3b9c6dd28253` (2026-12-31), kept as an independent nested Cargo
workspace. It is **not** part of RustyDesk's root workspace and is **not** linked into `rustydesk.exe`.

- Upstream: <https://github.com/HuhDept/WinRust>
- Copyright (c) 2026 Lemxy and WinRust contributors
- License: MIT OR Apache-2.0 (see `LICENSE-MIT` and `LICENSE-APACHE`; SPDX headers in each file win)

## What RustyDesk uses

`scripts/build-winrust.ps1` builds WinRust unchanged (all plugins via `scripts/build-plugins.ps1`, then
`plugin-launcher.exe` with them embedded) and publishes the result as `RustyDesk-Shell-Tools.exe` on
every RustyDesk release. RustyDesk's **Shell Tools** page (`crates/rf-app/src/shell_tools_view.rs`)
downloads and opens that installer on request. From there WinRust's own window offers the related
features:

- **Task Manager** — `plugins/rtaskmgr-win32`
- **Custom taskbar** — `plugins/topbar`
- **Windows UI replacement** — `plugins/rust-explorer`, `ReShell`, `plugins/rs-shell`
- **Windows optimizer** — `plugins/debloat`, `plugins/purge`, `plugins/wintools`

RustyDesk never applies WinRust's shell, taskbar or Explorer changes automatically: every change is
chosen, warned about and confirmed inside WinRust's installer, which saves the previous values and
offers a restore point. Upstream tracks updates to this tree through `.github/workflows/upstream-sync.yml`.

The upstream documentation files (`README*.md`, `CODE_SIGNING.md`, `ROADMAP*.md`, the AI training refusal
notices) and the files excluded from the copy (`.git`, `.github`, `target`, `payload`) are unchanged
upstream material apart from that exclusion.
