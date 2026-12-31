# Security policy

## Supported versions

Only the latest release gets security fixes. Open Settings › Updates › Check for updates to update an installed copy.

| Version | Supported |
|---|---|
| Latest release | Yes |
| Anything older | No: update first |

## Reporting a vulnerability

Please report security problems **privately**, not in a public issue:

- **GitHub:** [Report a vulnerability](https://github.com/OpKnock/RustyDesk/security/advisories/new)
  (the repository's private security advisories). This is the preferred way.

Tell us what an attacker can do, on which version, and how to reproduce it (a proof of concept
helps). A file manager touches many things that come from elsewhere: archives, folders from other
users or the network, Git repositories, settings imports, other apps' Open / Save dialogs, Ferry
connections on the local network. Reports about any of them are welcome.

## What happens next

- We confirm the report, usually within a day.
- We fix it on `main` and ship it in the next release, which for a real vulnerability is soon:
  past reports were fixed within one to two days.
- The advisory is published once the fixed release is out, crediting you unless you prefer
  otherwise.

## Scope

In scope: the RustyDesk app for Windows, its Open / Save dialog component, the Dock and desktop,
DirectLook, Ferry, RustyDesk AI (including how the API key is handled), the Shell Tools download
and launch path, the archive and copy engines, the updater, and the hyperdownload add-on. WinRust's
own components in `RustyDesk-Shell-Tools.exe` (Task Manager, Topbar, Rust Explorer / ReShell,
Debloat, Purge, WinTools) are upstream WinRust code — report those to
<https://github.com/HuhDept/WinRust> as well. Out of scope: problems that need an attacker who
already runs code as your user or as an administrator, and bugs in Windows itself (report those to
Microsoft).

Thanks to everyone who has reported problems privately so far, among them Ruchir317.
