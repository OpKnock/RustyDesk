//! RustyDesk AI (`Location::Ai`): an in-app chat assistant that talks to any OpenAI-compatible
//! chat-completions endpoint (OpenAI, OpenRouter, Groq, LM Studio, Ollama, ...).
//!
//! Configuration is read from the environment first, then from `ai.json` in the RustyDesk data
//! folder (`%APPDATA%\rustydesk\ai.json`):
//!   RUSTYDESK_AI_BASE_URL / base_url   default: OpenAI when a key is set, otherwise local Ollama
//!   RUSTYDESK_AI_MODEL    / model      default: gpt-4o-mini for OpenAI, llama3.2 otherwise
//!   RUSTYDESK_AI_API_KEY  / api_key    falls back to OPENAI_API_KEY
//!   RUSTYDESK_AI_SYSTEM   / system     optional system prompt override
//!
//! Network calls and folder listings run on the background executor; the interface thread never
//! waits on the network.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::*;
use rf_ui::input::{InputEvent, InputState};
use rf_ui::{FluentBuilder as _, Icon, IconName as L, h_flex, tokens::icon, v_flex};
use serde_json::{Value, json};

use crate::t;
use crate::theme::{self, Palette};

/// Maximum number of entries listed from a folder when attaching it as context.
const FOLDER_LIMIT: usize = 200;
/// Maximum number of earlier messages sent back as history.
const HISTORY_LIMIT: usize = 24;

/// User-visible hint shown in the box.
pub const PLACEHOLDER: &str = "Ask RustyDesk AI… (Enter sends, /clear resets, /folder attaches the current folder)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub system_prompt: String,
}

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn config_file_value(key: &str) -> Option<String> {
    let dir = rf_settings::app_dir()?;
    let text = std::fs::read_to_string(dir.join("ai.json")).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    value.get(key).and_then(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Read the AI provider settings: environment overrides `ai.json`, `ai.json` overrides defaults.
pub fn load_config() -> AiConfig {
    let file_key = config_file_value("api_key");
    let env_key = env_nonempty("RUSTYDESK_AI_API_KEY").or_else(|| env_nonempty("OPENAI_API_KEY"));
    let api_key = env_key.or(file_key);

    let base_url = env_nonempty("RUSTYDESK_AI_BASE_URL")
        .or_else(|| config_file_value("base_url"))
        .unwrap_or_else(|| {
            if api_key.is_some() {
                "https://api.openai.com/v1".to_string()
            } else {
                "http://127.0.0.1:11434/v1".to_string()
            }
        });
    let model = env_nonempty("RUSTYDESK_AI_MODEL")
        .or_else(|| config_file_value("model"))
        .unwrap_or_else(|| {
            if base_url.to_ascii_lowercase().contains("openai.com") {
                "gpt-4o-mini".to_string()
            } else {
                "llama3.2".to_string()
            }
        });
    let system_prompt = env_nonempty("RUSTYDESK_AI_SYSTEM")
        .or_else(|| config_file_value("system"))
        .unwrap_or_else(|| {
            "You are RustyDesk AI, the assistant built into the RustyDesk file manager for Windows. \
             Be concise and practical. When folder contents are attached, base your answer on them."
                .to_string()
        });
    AiConfig { base_url, model, api_key, system_prompt }
}

/// The chat-completions URL for a base URL (`https://host/v1` → `https://host/v1/chat/completions`).
pub fn endpoint(base_url: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    }
}

/// Build the JSON request body for a chat completion. `history` holds `(role, content)` pairs of
/// earlier turns; `prompt` is the new user message.
pub fn build_request(cfg: &AiConfig, history: &[(String, String)], prompt: &str) -> Value {
    let mut messages = Vec::with_capacity(history.len() + 2);
    if !cfg.system_prompt.trim().is_empty() {
        messages.push(json!({"role": "system", "content": cfg.system_prompt}));
    }
    for (role, content) in history.iter().rev().take(HISTORY_LIMIT).rev() {
        messages.push(json!({"role": role, "content": content}));
    }
    messages.push(json!({"role": "user", "content": prompt}));
    json!({"model": cfg.model, "messages": messages, "stream": false})
}

/// Parse a chat-completions reply: `choices[0].message.content`, either a string or an array of
/// content parts. Returns the server's `error.message` when the body carries an error.
pub fn parse_reply(body: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(body).map_err(|_| format!("Unexpected reply from the AI provider: {}", shorten(body, 300)))?;
    if let Some(err) = value.get("error") {
        let message = err.get("message").and_then(Value::as_str).or_else(|| err.as_str()).unwrap_or("unknown error");
        return Err(message.to_string());
    }
    let content = value.pointer("/choices/0/message/content").or_else(|| value.pointer("/choices/0/text"));
    let text = match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str).or_else(|| p.as_str()))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    };
    let text = text.trim().to_string();
    if text.is_empty() {
        return Err("The AI provider returned an empty reply.".to_string());
    }
    Ok(text)
}

fn shorten(s: &str, max: usize) -> String {
    let cleaned: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if cleaned.chars().count() <= max {
        cleaned
    } else {
        let mut out: String = cleaned.chars().take(max).collect();
        out.push('…');
        out
    }
}

/// A directory listing as compact text for the model. Off the interface thread: it touches the disk.
pub fn folder_context(dir: &Path, limit: usize) -> String {
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    let mut total = 0usize;
    let read = std::fs::read_dir(dir);
    let Err(err) = read else {
        let read = read.unwrap();
        for entry in read.flatten() {
            total += 1;
            if dirs.len() + files.len() >= limit {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                dirs.push(format!("{name}/"));
            } else {
                files.push(name);
            }
        }
        dirs.sort_by_key(|s| s.to_lowercase());
        files.sort_by_key(|s| s.to_lowercase());
        dirs.dedup();
        files.dedup();
        let shown = dirs.len() + files.len();
        let mut out = format!("Attached folder: {}\n", dir.display());
        if shown < total {
            out.push_str(&format!("({shown} of {total} items shown)\n"));
        }
        out.push_str("Folders:\n");
        for d in &dirs {
            out.push_str("- ");
            out.push_str(d);
            out.push('\n');
        }
        out.push_str("Files:\n");
        for f in &files {
            out.push_str("- ");
            out.push_str(f);
            out.push('\n');
        }
        return out;
    };
    format!("Attached folder: {}\n(Could not read the folder: {})\n", dir.display(), err)
}

/// Send a chat completion request. Blocking: call it off the interface thread.
pub fn send(cfg: &AiConfig, history: &[(String, String)], prompt: &str, folder: Option<&Path>) -> Result<String, String> {
    let mut user = String::new();
    if let Some(dir) = folder {
        user.push_str(&folder_context(dir, FOLDER_LIMIT));
        user.push_str("\n");
    }
    user.push_str(prompt);
    let body = build_request(cfg, history, &user);
    let payload = serde_json::to_vec(&body).map_err(|e| e.to_string())?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(120)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut request = agent
        .post(endpoint(&cfg.base_url))
        .header("User-Agent", format!("RustyDesk/{}", crate::installer::version()))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json");
    if let Some(key) = cfg.api_key.as_deref().filter(|k| !k.is_empty()) {
        request = request.header("Authorization", format!("Bearer {key}"));
    }
    let mut response = match request.send(&payload[..]) {
        Ok(response) => response,
        Err(err) => return Err(format!("Could not reach the AI provider at {}: {err}", endpoint(&cfg.base_url))),
    };
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap_or_default();
    if (200..300).contains(&status) {
        parse_reply(&text)
    } else {
        let message = parse_reply(&text).err().unwrap_or_else(|| shorten(&text, 300));
        Err(format!("The AI provider answered {status}: {message}"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    Error,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: Role,
    pub text: String,
}

/// The RustyDesk AI page: one chat per tab.
pub struct AiView {
    cfg: AiConfig,
    messages: Vec<ChatMessage>,
    input: Entity<InputState>,
    _sub: Subscription,
    pending: bool,
    attach_folder: bool,
    folder: Option<PathBuf>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl AiView {
    pub fn new(folder: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cfg = load_config();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(PLACEHOLDER));
        let sub = cx.subscribe_in(&input, window, |this, _input, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.send(window, cx);
            }
        });
        let focus = cx.focus_handle();
        input.update(cx, |state, cx| state.focus(window, cx));
        Self {
            cfg,
            messages: Vec::new(),
            input,
            _sub: sub,
            pending: false,
            attach_folder: false,
            folder,
            scroll: ScrollHandle::new(),
            focus,
        }
    }

    fn folder(&self) -> Option<PathBuf> {
        self.folder.clone().or_else(|| dirs::home_dir())
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        let prompt = self.input.read(cx).value().trim().to_string();
        if prompt.is_empty() {
            return;
        }
        self.input.update(cx, |state, cx| state.set_value("", window, cx));
        if prompt.eq_ignore_ascii_case("/clear") {
            self.messages.clear();
            cx.notify();
            return;
        }
        if prompt.eq_ignore_ascii_case("/folder") {
            self.attach_folder = !self.attach_folder;
            cx.notify();
            return;
        }
        // The user's own message is shown without the injected folder listing.
        self.messages.push(ChatMessage { role: Role::User, text: prompt.clone() });
        let history: Vec<(String, String)> = self
            .messages
            .iter()
            .filter(|m| m.role != Role::Error)
            .map(|m| ((if m.role == Role::User { "user" } else { "assistant" }).to_string(), m.text.clone()))
            .collect();
        // history includes the prompt just pushed: drop its last entry so it is not sent twice.
        let history = if history.is_empty() { history } else { history[..history.len() - 1].to_vec() };
        // Refresh configuration between turns so editing ai.json or the environment takes effect.
        self.cfg = load_config();
        let cfg = self.cfg.clone();
        let folder = self.attach_folder.then(|| self.folder()).flatten();
        self.pending = true;
        self.scroll.scroll_to_bottom();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let reply = cx
                .background_executor()
                .spawn(async move { send(&cfg, &history, &prompt, folder.as_deref()) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pending = false;
                match reply {
                    Ok(text) => view.messages.push(ChatMessage { role: Role::Assistant, text }),
                    Err(err) => view.messages.push(ChatMessage { role: Role::Error, text: err }),
                }
                view.scroll.scroll_to_bottom();
                cx.notify();
            });
        })
        .detach();
    }

    fn open_folder_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let _ = window;
        #[cfg(windows)]
        {
            let (tx, rx) = futures::channel::oneshot::channel::<Option<PathBuf>>();
            let title = t!("Choose the folder RustyDesk AI should look at").to_string();
            rf_win::sta::run(move |owner| {
                let _ = tx.send(rf_win::dialogs::pick(owner, &title, rf_win::dialogs::Pick::Folder));
            });
            cx.spawn(async move |this, cx| {
                let Ok(Some(path)) = rx.await else { return };
                let _ = this.update(cx, |view, cx| {
                    view.folder = Some(path);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    fn render_message(&self, msg: &ChatMessage, p: &Palette) -> AnyElement {
        let (label, color, tint) = match msg.role {
            Role::User => ("You", p.text_secondary, p.hover),
            Role::Assistant => ("RustyDesk AI", p.accent, p.card_bg),
            Role::Error => ("Error", rgb(0xe5484d).into(), p.card_bg),
        };
        v_flex()
            .w_full()
            .gap_1()
            .px_4()
            .py_2()
            .rounded(theme::RADIUS_SM)
            .bg(tint)
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(color).child(label))
            .child(div().text_sm().text_color(p.text).child(msg.text.clone()))
            .into_any_element()
    }
}

impl Render for AiView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let me = cx.entity().downgrade();
        let pending = self.pending;
        let attach = self.attach_folder;
        let folder_label = match self.folder() {
            Some(dir) => dir.display().to_string(),
            None => "(no folder)".to_string(),
        };
        let provider = format!("{} · {}", self.cfg.model, endpoint(&self.cfg.base_url));

        let mut list = v_flex().id("ai-messages").flex_1().min_h_0().w_full().overflow_y_scroll().track_scroll(&self.scroll).gap_2().px_5().py_4();
        if self.messages.is_empty() {
            list = list.child(
                v_flex()
                    .gap_2()
                    .p_4()
                    .rounded(theme::RADIUS_SM)
                    .bg(p.card_bg)
                    .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(t!("RustyDesk AI")))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(t!("Ask about the folder you are looking at, summarize files, draft names, or get help with RustyDesk. Attach the current folder for grounded answers.")),
                    )
                    .child(div().text_xs().text_color(p.text_tertiary).child(provider.clone())),
            );
        }
        for msg in &self.messages {
            list = list.child(self.render_message(msg, &p));
        }
        if pending {
            list = list.child(div().px_4().py_2().text_sm().text_color(p.text_secondary).child(t!("Thinking…")));
        }

        let attach_me = me.clone();
        let attach_button = rf_ui::a11y::button(div().id("ai-attach"), if attach { t!("Folder attached") } else { t!("Attach folder") })
            .px_3()
            .h(px(30.))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_xs()
            .cursor_pointer()
            .when(attach, |d| d.bg(p.accent).text_color(p.accent_text))
            .when(!attach, |d| d.bg(p.hover).text_color(p.text_secondary).hover(|s| s.text_color(p.text)))
            .child(if attach { t!("Folder attached") } else { t!("Attach folder") })
            .on_click(move |_, window, cx| {
                let _ = attach_me.update(cx, |view: &mut AiView, cx| {
                    view.attach_folder = !view.attach_folder;
                    let _ = window;
                    cx.notify();
                });
            });

        let pick_me = me.clone();
        let pick_button = rf_ui::a11y::button(div().id("ai-pick"), folder_label.clone())
            .px_3()
            .h(px(30.))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_xs()
            .bg(p.hover)
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(|s| s.text_color(p.text))
            .child(folder_label)
            .on_click(move |_, window, cx| {
                let _ = pick_me.update(cx, |view: &mut AiView, cx| view.open_folder_picker(window, cx));
            });

        let clear_me = me.clone();
        let clear_button = rf_ui::a11y::button(div().id("ai-clear"), t!("Clear chat"))
            .px_3()
            .h(px(30.))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_xs()
            .bg(p.hover)
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(|s| s.text_color(p.text))
            .child(t!("Clear chat"))
            .on_click(move |_, _, cx| {
                let _ = clear_me.update(cx, |view: &mut AiView, cx| {
                    view.messages.clear();
                    cx.notify();
                });
            });

        let send_me = me.clone();
        let send_button = rf_ui::a11y::button(div().id("ai-send"), t!("Send"))
            .h(px(32.))
            .px_4()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .when(pending, |d| d.bg(p.hover).text_color(p.text_tertiary))
            .when(!pending, |d| d.bg(p.accent).text_color(p.accent_text).cursor_pointer().hover(|s| s.opacity(0.9)))
            .child(t!("Send"))
            .on_click(move |_, window, cx| {
                let _ = send_me.update(cx, |view: &mut AiView, cx| view.send(window, cx));
            });

        v_flex()
            .id("ai-view")
            .track_focus(&self.focus)
            .size_full()
            .text_color(p.text)
            .child(
                h_flex()
                    .gap_3()
                    .px_5()
                    .pt_4()
                    .pb_3()
                    .items_center()
                    .child(
                        div()
                            .size(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.))
                            .bg(p.accent.opacity(0.14))
                            .child(Icon::new(L::Sparkles).size(icon::MD).text_color(p.accent)),
                    )
                    .child(v_flex().min_w_0().child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(t!("RustyDesk AI"))).child(div().text_xs().text_color(p.text_secondary).child(provider)))
                    .child(div().flex_1())
                    .child(attach_button)
                    .child(pick_button)
                    .child(clear_button),
            )
            .child(div().h(px(1.)).bg(p.divider))
            .child(list)
            .child(div().h(px(1.)).bg(p.divider))
            .child(
                h_flex()
                    .gap_2()
                    .px_5()
                    .py_3()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(crate::text_menu::input(&self.input)))
                    .child(send_button),
            )
    }
}

#[cfg(test)]
mod tests {
    // Explicit imports: `use super::*` would also pull in `gpui::test` (its attribute macro) and shadow `#[test]`.
    use super::{AiConfig, build_request, endpoint, folder_context, parse_reply};

    fn cfg() -> AiConfig {
        AiConfig {
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            api_key: Some("test".into()),
            system_prompt: "sys".into(),
        }
    }

    #[test]
    fn endpoint_appends_chat_completions_once() {
        assert_eq!(endpoint("https://api.openai.com/v1"), "https://api.openai.com/v1/chat/completions");
        assert_eq!(endpoint("http://127.0.0.1:11434/v1/"), "http://127.0.0.1:11434/v1/chat/completions");
        assert_eq!(endpoint("https://host/v1/chat/completions"), "https://host/v1/chat/completions");
    }

    #[test]
    fn request_carries_system_history_and_prompt() {
        let history = vec![("user".to_string(), "hi".to_string()), ("assistant".to_string(), "hello".to_string())];
        let body = build_request(&cfg(), &history, "what is next?");
        assert_eq!(body["model"], "gpt-4o-mini");
        assert_eq!(body["stream"], false);
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[3]["content"], "what is next?");
    }

    #[test]
    fn reply_parses_string_parts_and_errors() {
        assert_eq!(parse_reply(r#"{"choices":[{"message":{"content":" hi "}}]}"#).unwrap(), "hi");
        assert_eq!(
            parse_reply(r#"{"choices":[{"message":{"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}]}}]}"#).unwrap(),
            "ab"
        );
        assert!(parse_reply(r#"{"error":{"message":"no key"}}"#).unwrap_err().contains("no key"));
        assert!(parse_reply("not json").is_err());
        assert!(parse_reply(r#"{"choices":[]}"#).is_err());
    }

    #[test]
    fn folder_context_lists_directories_first() {
        let dir = std::env::temp_dir().join(format!("rustydesk-ai-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("note.txt"), "x").unwrap();
        let text = folder_context(&dir, 10);
        let sub = text.find("sub/").unwrap();
        let note = text.find("note.txt").unwrap();
        assert!(sub < note, "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
