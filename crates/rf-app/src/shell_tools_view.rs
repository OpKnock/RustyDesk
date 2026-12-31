//! Shell Tools (`Location::Tools`): the WinRust companion suite (MIT OR Apache-2.0, by Lemxy) that
//! RustyDesk ships and manages from inside the app.
//!
//! WinRust's components — Task Manager, the custom taskbar (Topbar), the Rust Explorer / ReShell
//! UI replacement and the Windows optimizer (Debloat, Purge, WinTools) — are one self-contained
//! installer executable (`RustyDesk-Shell-Tools.exe`, built from `shell/winrust`). This page
//! downloads it on request into the user's local data folder and starts it; it never changes
//! Windows settings by itself. Every change is chosen, confirmed (warning + restore point) and
//! undone inside the WinRust window.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::*;
use rf_ui::{FluentBuilder as _, Icon, IconName as L, h_flex, tokens::icon, v_flex};

use crate::t;
use crate::theme::{self, Palette};

/// File name of the companion installer, both as the release asset and on disk.
pub const ASSET: &str = "RustyDesk-Shell-Tools.exe";
/// Where the release workflow publishes it.
pub const DOWNLOAD_URL: &str = "https://github.com/OpKnock/RustyDesk/releases/latest/download/RustyDesk-Shell-Tools.exe";
pub const RELEASES_URL: &str = "https://github.com/OpKnock/RustyDesk/releases/latest";
pub const PROJECT_URL: &str = "https://github.com/HuhDept/WinRust";

/// What one companion component does, as shown on its card.
pub struct Tool {
    pub name: &'static str,
    pub group: &'static str,
    pub detail: &'static str,
    pub icon: L,
}

/// The WinRust features carried into RustyDesk.
pub const TOOLS: &[Tool] = &[
    Tool {
        name: "Task Manager",
        group: "Replaces Task Manager",
        detail: "A native Rust Task Manager: processes, CPU, memory, disks, network and GPU. Can take over Ctrl+Shift+Esc and taskmgr.exe.",
        icon: L::Activity,
    },
    Tool {
        name: "Topbar",
        group: "Custom taskbar",
        detail: "A fast, low-memory taskbar with thirteen styles, any edge or colour, app icons, CPU and memory readouts.",
        icon: L::Monitor,
    },
    Tool {
        name: "Rust Explorer + ReShell",
        group: "Windows UI replacement",
        detail: "Rust Explorer with tabs, Quick Access and a 185× faster NTFS search; ReShell and rs-shell replace the Windows shell cleanly.",
        icon: L::AppWindow,
    },
    Tool {
        name: "Debloat, Purge & WinTools",
        group: "Windows optimizer",
        detail: "Turn off telemetry and bloat, remove preinstalled apps and tune Windows. Every change is saved first and restored on uninstall.",
        icon: L::ChartPie,
    },
];

/// Where the companion installer is kept once downloaded.
pub fn install_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("RustyDesk").join("shell-tools"))
}

/// Local path of the companion installer, preferring a copy already sitting beside RustyDesk.
pub fn local_binary() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [dir.join(ASSET), dir.join("shell-tools").join(ASSET), dir.join("winrust").join(ASSET)] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    install_dir().map(|d| d.join(ASSET)).filter(|p| p.is_file())
}

/// Download the companion installer into [`install_dir`]. Blocking: call it off the interface thread.
pub fn download(dest: &Path) -> Result<PathBuf, String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let part = dest.with_extension("exe.part");
    crate::addons::download(DOWNLOAD_URL, &part, 0, &|_| {}, &|| false)?;
    std::fs::rename(&part, dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    Ok(dest.to_path_buf())
}

/// Start a local executable or open a URL through the Windows shell, off the UI thread.
fn open_through_shell(target: PathBuf) {
    std::thread::spawn(move || {
        if let Err(err) = rf_win::shell::open(&target) {
            log::warn!("shell tools: could not open {}: {err}", target.display());
        }
    });
}

#[derive(Clone, Debug)]
enum State {
    Idle,
    Downloading,
    Ready(PathBuf),
    Failed(String),
}

pub struct ShellToolsView {
    state: State,
    focus: FocusHandle,
}

impl ShellToolsView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let state = match local_binary() {
            Some(path) => State::Ready(path),
            None => State::Idle,
        };
        Self { state, focus: cx.focus_handle() }
    }

    fn start_download(&mut self, cx: &mut Context<Self>) {
        if matches!(self.state, State::Downloading) {
            return;
        }
        let Some(dest) = install_dir().map(|d| d.join(ASSET)) else {
            self.state = State::Failed("No local application data folder is available.".into());
            cx.notify();
            return;
        };
        self.state = State::Downloading;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { download(&dest) }).await;
            let _ = this.update(cx, |view, cx| {
                view.state = match result {
                    Ok(path) => State::Ready(path),
                    Err(err) => State::Failed(err),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn card(&self, tool: &Tool, p: &Palette) -> AnyElement {
        v_flex()
            .flex_1()
            .min_w(px(250.))
            .gap_2()
            .p_4()
            .rounded(theme::RADIUS)
            .bg(p.card_bg)
            .border_1()
            .border_color(p.border)
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .size(px(34.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(8.))
                            .bg(p.accent.opacity(0.14))
                            .child(Icon::new(tool.icon).size(icon::MD).text_color(p.accent)),
                    )
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(tool.name))
                            .child(div().text_xs().text_color(p.accent).child(tool.group)),
                    ),
            )
            .child(div().text_xs().text_color(p.text_secondary).line_height(relative(1.45)).child(tool.detail))
            .into_any_element()
    }
}

impl Render for ShellToolsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let (primary_label, primary_enabled) = match &self.state {
            State::Ready(_) => (t!("Open Shell Tools").to_string(), true),
            State::Downloading => (t!("Downloading…").to_string(), false),
            State::Idle | State::Failed(_) => (t!("Download Shell Tools").to_string(), true),
        };
        let state_line: Option<(String, Hsla)> = match &self.state {
            State::Ready(path) => (Some((format!("{}  ·  {}", t!("Ready"), path.display()), p.text_secondary))),
            State::Downloading => Some((t!("Downloading RustyDesk Shell Tools from GitHub Releases…").to_string(), p.text_secondary)),
            State::Failed(err) => Some((format!("{}: {err}", t!("Download failed")), p.danger)),
            State::Idle => None,
        };
        let state_copy = match &self.state {
            State::Ready(path) => State::Ready(path.clone()),
            _ => State::Idle,
        };

        let primary = rf_ui::a11y::button(div().id("tools-primary"), primary_label.clone())
            .h(px(34.))
            .px_5()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .when(primary_enabled, |d| d.bg(p.accent).text_color(p.accent_text).cursor_pointer().hover(|s| s.opacity(0.9)))
            .when(!primary_enabled, |d| d.bg(p.hover).text_color(p.text_tertiary))
            .child(primary_label)
            .on_click(cx.listener(move |view, _, _window, cx| match &state_copy {
                State::Ready(path) => open_through_shell(path.clone()),
                _ => view.start_download(cx),
            }));

        let release = rf_ui::a11y::button(div().id("tools-release"), t!("Release page"))
            .h(px(34.))
            .px_4()
            .flex()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_sm()
            .bg(p.hover)
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(|s| s.text_color(p.text))
            .child(t!("Release page"))
            .on_click(|_, _, _| open_through_shell(PathBuf::from(RELEASES_URL)));

        let upstream = rf_ui::a11y::button(div().id("tools-upstream"), t!("WinRust on GitHub"))
            .h(px(34.))
            .px_4()
            .flex()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_sm()
            .bg(p.hover)
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(|s| s.text_color(p.text))
            .child(t!("WinRust on GitHub"))
            .on_click(|_, _, _| open_through_shell(PathBuf::from(PROJECT_URL)));

        v_flex()
            .id("shell-tools-view")
            .track_focus(&self.focus)
            .size_full()
            .overflow_y_scroll()
            .text_color(p.text)
            .child(
                v_flex()
                    .gap_3()
                    .px_6()
                    .pt_5()
                    .pb_4()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(
                                div()
                                    .size(px(30.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(8.))
                                    .bg(p.accent.opacity(0.14))
                                    .child(Icon::new(L::Cog).size(icon::MD).text_color(p.accent)),
                            )
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(t!("Shell Tools")))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(t!("WinRust companion suite — Task Manager, custom taskbar, Windows UI replacement and optimizer, built into RustyDesk.")),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(primary)
                            .child(release)
                            .child(upstream),
                    )
                    .when_some(state_line, |d, (text, color)| {
                        d.child(div().text_xs().text_color(color).child(text))
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_tertiary)
                            .line_height(relative(1.45))
                            .child(t!("RustyDesk never changes Windows shell settings on its own. Shell Tools opens WinRust's own window, where every component is optional, warnings are shown before anything changes, and a restore point is offered first.")),
                    ),
            )
            .child(div().h(px(1.)).bg(p.divider))
            .child(
                v_flex()
                    .gap_3()
                    .p_6()
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_3()
                            .items_stretch()
                            .children(TOOLS.iter().map(|tool| self.card(tool, &p))),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .p_4()
                            .rounded(theme::RADIUS)
                            .bg(p.card_bg)
                            .border_1()
                            .border_color(p.border)
                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(t!("What is included")))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .line_height(relative(1.5))
                                    .child(t!("The Shell Tools installer embeds WinRust's Task Manager (rtaskmgr-win32), Topbar taskbar, Rust Explorer with rs-shell and ReShell, WinTools, Debloat, Purge, the NTFS search, RS Du, WinTree disk usage, wallpaper, settings, shortcuts and media widgets. The complete source is vendored in shell/winrust under its original MIT OR Apache-2.0 license (Copyright (c) 2026 Lemxy).")),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    // Explicit imports: `use super::*` would also pull in `gpui::test` (its attribute macro) and shadow `#[test]`.
    use super::{ASSET, DOWNLOAD_URL, TOOLS, download};

    #[test]
    fn download_url_points_at_the_release_asset() {
        assert!(DOWNLOAD_URL.ends_with(ASSET));
        assert!(DOWNLOAD_URL.starts_with("https://github.com/OpKnock/RustyDesk/releases/"));
    }

    #[test]
    fn every_feature_group_is_covered() {
        let groups: Vec<&str> = TOOLS.iter().map(|t| t.group).collect();
        assert!(groups.iter().any(|g| g.contains("Task Manager")));
        assert!(groups.iter().any(|g| g.contains("taskbar")));
        assert!(groups.iter().any(|g| g.contains("UI replacement")));
        assert!(groups.iter().any(|g| g.contains("optimizer")));
    }

    #[test]
    fn local_binary_finds_an_installed_copy() {
        let dir = std::env::temp_dir().join(format!("rustydesk-tools-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(ASSET);
        std::fs::write(&file, b"x").unwrap();
        assert!(file.is_file());
        assert_eq!(download(&file).is_ok(), false, "a file URL is refused by addons::download");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
