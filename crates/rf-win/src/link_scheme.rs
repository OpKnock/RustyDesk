//! `rustydesk://` links: a click on a web page (RustyDesk's add-ons) opens the add-on's card in this rustydesk.
//!
//! WHAT A LINK MAY DO. Any page can offer such a link, so it only shows a card: installing stays a click in the app. What the browser
//! hands over is one argument after [`ARG`], read by [`addon_of`]: a known shape or nothing. It never becomes a path or an option.

use windows_registry::CURRENT_USER;

/// The option the registered command gives the link after: `rustydesk.exe --link "rustydesk://addon/hypersnip"`.
pub const ARG: &str = "--link";
const SCHEME: &str = "rustydesk";

/// Registers the scheme for this user, for the copy `exe`.
pub fn register(exe: &str, classes_root: &str) -> anyhow::Result<()> {
    let key = CURRENT_USER.create(format!(r"{classes_root}\{SCHEME}"))?;
    key.set_string("", "URL:rustydesk")?;
    // (its being there is what makes the class a link scheme; it has no text)
    key.set_string("URL Protocol", "")?;
    key.create("DefaultIcon")?.set_string("", format!("\"{exe}\",0"))?;
    key.create(r"shell\open\command")?.set_string("", command(exe))?;
    Ok(())
}

/// Takes the scheme away again, when it is the copy `exe` that has it (another copy's stays).
pub fn unregister(exe: &str, classes_root: &str) {
    let ours = CURRENT_USER
        .open(format!(r"{classes_root}\{SCHEME}\shell\open\command"))
        .and_then(|k| k.get_string(""))
        .is_ok_and(|c| c.eq_ignore_ascii_case(&command(exe)));
    if ours {
        let _ = CURRENT_USER.create(classes_root).and_then(|k| k.remove_tree(SCHEME));
    }
}

fn command(exe: &str) -> String {
    format!("\"{exe}\" {ARG} \"%1\"")
}

/// The add-on a link names: `rustydesk://addon/<id>`, with the ids the add-on list allows. Anything else is `None`.
pub fn addon_of(link: &str) -> Option<&str> {
    let (scheme, rest) = link.trim().split_once("://")?;
    let (kind, id) = rest.split_once('/')?;
    let id = id.strip_suffix('/').unwrap_or(id);
    let plain = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    (scheme.eq_ignore_ascii_case(SCHEME) && kind.eq_ignore_ascii_case("addon") && plain).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_names_an_addon_or_nothing() {
        assert_eq!(addon_of("rustydesk://addon/hypersnip"), Some("hypersnip"));
        assert_eq!(addon_of("RustyDesk://Addon/rusty-rdc/"), Some("rusty-rdc"), "browsers may add the last slash");
        let long = format!("rustydesk://addon/{}", "a".repeat(65));
        for bad in [
            "", "hypersnip", "rustydesk:addon/hypersnip", "rustydesk://addon/", "rustydesk://addon", "rustydesk://settings/dock",
            "rustydesk://addon/../x", r"rustydesk://addon/C:\x.exe", "rustydesk://addon/a b", "rustydesk://addon/a\" --pick x",
            "rustydesk://addon/a?install=1", "rustydesk://addon/a#b", "rustydesk://addon/A", "https://addon/hypersnip", &long,
        ] {
            assert_eq!(addon_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_scheme_is_registered_and_only_its_own_copy_removes_it() {
        let root = format!(r"Software\rf-test-link-{}\Classes", std::process::id());
        let exe = r"C:\Program Files\rf\rustydesk.exe";
        register(exe, &root).unwrap();
        let key = CURRENT_USER.open(format!(r"{root}\rustydesk")).unwrap();
        assert_eq!(key.get_string("URL Protocol").unwrap(), "");
        assert_eq!(
            key.open(r"shell\open\command").unwrap().get_string("").unwrap(),
            r#""C:\Program Files\rf\rustydesk.exe" --link "%1""#
        );
        unregister(r"D:\portable\rustydesk.exe", &root);
        assert!(CURRENT_USER.open(format!(r"{root}\rustydesk")).is_ok(), "another copy's");
        unregister(exe, &root);
        assert!(CURRENT_USER.open(format!(r"{root}\rustydesk")).is_err());
        let _ = CURRENT_USER.remove_tree(format!(r"Software\rf-test-link-{}", std::process::id()));
    }
}
