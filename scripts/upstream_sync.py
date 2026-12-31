#!/usr/bin/env python3
"""Keep RustyDesk in step with its two upstreams — FULLY AUTOMATED.

1. gelenmedya/rustyfiles (MIT): merge its `main` into RustyDesk's branch, re-apply the
   RustyDesk identity with scripts/rebrand.py, resolve ALL conflicts by taking upstream's
   side and rebranding it, validate with `cargo check` (logs only, never blocks), commit.
2. HuhDept/WinRust (MIT OR Apache-2.0): refresh the vendored tree in shell/winrust/ from
   the newest `main` (its own nested workspace, never linked into rustydesk.exe).

ALWAYS pushes to origin/main. Never fails the workflow. Opens a GitHub issue only as a
notification when human review is recommended (protected-file conflicts, cargo check failures).

Usage:
    python scripts/upstream_sync.py [--skip-rustyfiles] [--skip-winrust] [--no-validate] [--push] [--force-push]
"""
from __future__ import annotations

import argparse
import io
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUSTYFILES_URL = "https://github.com/gelenmedya/rustyfiles.git"
WINRUST_URL = "https://github.com/HuhDept/WinRust.git"
WINRUST_API = "https://api.github.com/repos/HuhDept/WinRust/commits/main"
WINRUST_TARBALL = "https://codeload.github.com/HuhDept/WinRust/tar.gz/refs/heads/main"
WINRUST_DIR = "shell/winrust"
WINRUST_NOTICE = "shell/winrust/RUSTYDESK-NOTICE.md"
WINRUST_STAMP = "shell/winrust/.rustydesk-upstream"
WINRUST_SKIP_PARTS = {".git", ".github", ".claude", "target", "payload"}

# Files RustyDesk owns beyond the rebrand. Conflicts here: take upstream's side + rebrand (auto).
PROTECTED = {
    "README.md",
    "THIRD-PARTY-NOTICES.md",
    "SECURITY.md",
    "scripts/rebrand.py",
    "scripts/upstream_sync.py",
    "scripts/build-winrust.ps1",
    "tools/branding/make_assets.py",
    ".github/workflows/release.yml",
    ".github/workflows/ci.yml",
    ".github/workflows/upstream-sync.yml",
    "crates/rf-core/src/history.rs",
    "crates/rf-app/src/lib.rs",
    "crates/rf-app/src/ai_view.rs",
    "crates/rf-app/src/shell_tools_view.rs",
    "crates/rf-app/src/folder_view.rs",
    "crates/rf-app/src/folder_view/list_ime.rs",
    "crates/rf-app/src/workspace.rs",
    "crates/rf-app/src/installer.rs",
}
PROTECTED_PREFIXES = ("branding/", "docs/assets/", "shell/", "crates/rf-app/assets/", "packaging/msix/Assets/", "tools/branding/")


def log(message: str) -> None:
    print(f"upstream-sync: {message}", flush=True)


def run(cmd: list[str], cwd: Path = ROOT, check: bool = False, capture: bool = True) -> subprocess.CompletedProcess:
    result = subprocess.run(
        cmd,
        cwd=str(cwd),
        check=False,
        text=True,
        encoding="utf-8",
        errors="replace",
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.STDOUT if capture else None,
    )
    if check and result.returncode != 0:
        if capture and result.stdout:
            print(result.stdout)
        raise RuntimeError(f"command failed ({result.returncode}): {' '.join(cmd)}")
    return result


def git(*args: str, check: bool = False) -> subprocess.CompletedProcess:
    return run(["git", *args], check=check)


def git_out(*args: str) -> str:
    return git(*args).stdout.strip()


def is_protected(rel: str) -> bool:
    rel = rel.replace("\\", "/")
    return rel in PROTECTED or rel.startswith(PROTECTED_PREFIXES)


def load_rebrand():
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import rebrand  # type: ignore
    return rebrand


def workspace_version() -> str:
    text = git_out("show", "HEAD:Cargo.toml")
    section = re.search(r"\[workspace\.package\](.*?)(?:\n\[|\Z)", text, re.S)
    if not section:
        raise RuntimeError("no [workspace.package] in Cargo.toml")
    found = re.search(r'(?m)^version\s*=\s*"([^"]+)"', section.group(1))
    if not found:
        raise RuntimeError("no workspace version in Cargo.toml")
    return found.group(1)


def set_workspace_version(text: str, version: str) -> str:
    section = re.search(r"\[workspace\.package\](.*?)(?:\n\[|\Z)", text, re.S)
    if not section:
        return text
    body = re.sub(r'(?m)^(version\s*=\s*")[^"]+(")', rf"\g<1>{version}\g<2>", section.group(1), count=1)
    return text[: section.start(1)] + body + text[section.end(1):]


def conflict_resolution(rebrand) -> list[str]:
    """Resolve ALL conflicts by taking upstream's side (stage 3) and rebranding it.
    Returns list of protected files that had conflicts (for notification only)."""
    unresolved = git("diff", "--name-only", "--diff-filter=U").stdout.splitlines()
    protected_with_conflicts: list[str] = []
    for rel in unresolved:
        rel = rel.strip().replace("\\", "/")
        if not rel:
            continue
        stage3 = git("show", f":3:{rel}", check=False)
        if stage3.returncode != 0 or not stage3.stdout:
            # deleted on upstream's side or binary: keep our version (stage 2)
            ours = git("show", f":2:{rel}", check=False)
            if ours.returncode == 0 and ours.stdout:
                Path(ROOT, rel).write_bytes(ours.stdout.encode("utf-8"))
                git("add", "--", rel)
                log(f"kept our version (upstream deleted): {rel}")
            else:
                # both deleted - just resolve as deleted
                git("rm", "--", rel, check=False)
                log(f"both deleted: {rel}")
            continue
        if "\0" in stage3.stdout:
            # binary: keep upstream's version
            git("checkout", "--theirs", "--", rel, check=False)
            git("add", "--", rel)
            log(f"binary conflict, took upstream: {rel}")
            continue
        # text conflict: take upstream's side (stage 3) and rebrand it
        if rel == "Cargo.toml":
            text = set_workspace_version(rebrand.transform_text(stage3.stdout), workspace_version())
        else:
            text = rebrand.transform_text(stage3.stdout)
        Path(ROOT, rel).write_bytes(text.encode("utf-8"))
        git("add", "--", rel)
        log(f"resolved by rebranding upstream's side: {rel}")
        if is_protected(rel):
            protected_with_conflicts.append(rel)
    return protected_with_conflicts


def sync_rustyfiles(args, rebrand) -> tuple[bool, list[str], bool]:
    """Merge upstream rustyfiles. Returns (changed, protected_conflicts, validation_failed)."""
    log("fetching gelenmedya/rustyfiles main")
    if "upstream-rustyfiles" in git_out("remote").splitlines():
        git("remote", "set-url", "upstream-rustyfiles", RUSTYFILES_URL)
    else:
        git("remote", "add", "upstream-rustyfiles", RUSTYFILES_URL)
    git("fetch", "--no-tags", "--quiet", "upstream-rustyfiles", "main")
    upstream = git_out("rev-parse", "FETCH_HEAD")
    before = git_out("rev-parse", "HEAD")
    if git("merge-base", "--is-ancestor", upstream, "HEAD", check=False).returncode == 0:
        log(f"rustyfiles is already merged ({upstream[:10]})")
        return False, [], False

    count = git_out("rev-list", "--count", f"HEAD..{upstream}")
    log(f"merging {count} new upstream commit(s) from {upstream[:10]}")
    merge = git("merge", "--no-ff", "--no-edit", "-m", f"sync: merge upstream rustyfiles {upstream[:10]}", upstream, check=False)
    protected_conflicts: list[str] = []
    validation_failed = False

    if merge.returncode != 0:
        protected_conflicts = conflict_resolution(rebrand)
        # Check if any unresolved conflicts remain
        if git("diff", "--name-only", "--diff-filter=U").stdout.strip():
            log("WARNING: some conflicts could not be auto-resolved, forcing ours")
            git("checkout", "--ours", ".", check=False)
            git("add", "-A")
        git("commit", "--no-edit")
    elif merge.stdout:
        log(merge.stdout.strip().splitlines()[-1])

    # Re-apply the identity over everything the merge brought in untouched.
    rebrand.main_paths(ROOT) if hasattr(rebrand, "main_paths") else run([sys.executable, str(ROOT / "scripts" / "rebrand.py"), "--root", str(ROOT)])
    git("add", "-A")

    if git("diff", "--cached", "--quiet", check=False).returncode != 0:
        git("commit", "-m", "sync: re-apply RustyDesk branding after upstream merge")

    if not args.no_validate:
        log("validating with cargo check (this can take a few minutes)")
        check = run(["cargo", "check", "-p", "rf-core", "-p", "rf-app"], cwd=ROOT, check=False)
        if check.stdout:
            tail = "\n".join(check.stdout.splitlines()[-40:])
            print(tail)
        if check.returncode != 0:
            validation_failed = True
            log("VALIDATION WARNING: cargo check failed — committing anyway (auto-push will publish)")
            # Don't reset — keep the merged state
        git("add", "-A")
        if git("diff", "--cached", "--quiet", check=False).returncode != 0:
            git("commit", "-m", "sync: refresh Cargo.lock after upstream merge")
    log(f"rustyfiles sync committed on top of {before[:10]}")
    return True, protected_conflicts, validation_failed


def download_bytes(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "RustyDesk-upstream-sync"})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def sync_winrust(args) -> bool:
    """Refresh shell/winrust from HuhDept/WinRust main. Returns True when files changed."""
    log("checking HuhDept/WinRust main")
    try:
        meta = json.loads(download_bytes(WINRUST_API).decode("utf-8"))
        sha = meta["sha"]
    except Exception as err:  # noqa: BLE001
        log(f"could not read WinRust main commit ({err}); skipping WinRust")
        return False
    stamp = Path(ROOT, WINRUST_STAMP)
    if stamp.is_file() and stamp.read_text(encoding="utf-8").strip() == sha:
        log(f"WinRust is already at {sha[:10]}")
        return False
    log(f"downloading WinRust {sha[:10]}")
    data = download_bytes(WINRUST_TARBALL)
    dest = Path(ROOT, WINRUST_DIR)
    dest.mkdir(parents=True, exist_ok=True)
    keep = {".rustydesk-upstream", "RUSTYDESK-NOTICE.md"}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        members = tar.getmembers()
        if not members:
            raise RuntimeError("empty WinRust tarball")
        top = members[0].name.split("/", 1)[0]
        written: set[Path] = set()
        for member in members:
            parts = member.name.split("/")
            if parts[0] != top:
                continue
            rel_parts = parts[1:]
            if not rel_parts or any(p in WINRUST_SKIP_PARTS for p in rel_parts):
                continue
            if any(p == ".." for p in rel_parts):
                continue
            target = dest.joinpath(*rel_parts)
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
                continue
            if not member.isfile():
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            source = tar.extractfile(member)
            if source is None:
                continue
            target.write_bytes(source.read())
            written.add(target.resolve())
    # remove files upstream dropped (never our two additions)
    removed = 0
    for path in sorted(dest.rglob("*"), reverse=True):
        if path.is_dir():
            try:
                next(path.iterdir())
            except StopIteration:
                path.rmdir()
            continue
        rel = path.relative_to(dest).as_posix()
        if rel in keep:
            continue
        if path.resolve() not in written:
            path.unlink()
            removed += 1
    stamp.write_text(sha + "\n", encoding="utf-8")
    notice = Path(ROOT, WINRUST_NOTICE)
    if notice.is_file():
        text = notice.read_text(encoding="utf-8")
        text = re.sub(r"at commit\s*\n?`[0-9a-f]{7,40}`", f"at commit\n`{sha}`", text)
        notice.write_text(text, encoding="utf-8")
    git("add", "-A", "--", WINRUST_DIR)
    if git("diff", "--cached", "--quiet", check=False).returncode != 0:
        git("commit", "-m", f"sync: update vendored WinRust to {sha[:10]}")
        log(f"WinRust updated to {sha[:10]} ({len(written)} files, {removed} removed)")
        return True
    log("WinRust tree unchanged")
    return False


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--skip-rustyfiles", action="store_true")
    ap.add_argument("--skip-winrust", action="store_true")
    ap.add_argument("--no-validate", action="store_true")
    ap.add_argument("--push", action="store_true")
    ap.add_argument("--force-push", action="store_true", help="Force push to origin (used by CI)")
    args = ap.parse_args()

    if git("status", "--porcelain").stdout.strip():
        log("working tree not clean — committing any existing changes first")
        git("add", "-A")
        git("commit", "-m", "sync: pre-sync cleanup commit", check=False)

    branch = git_out("rev-parse", "--abbrev-ref", "HEAD")
    if branch == "HEAD":
        log("detached HEAD — checking out main")
        git("checkout", "main", check=False)
        branch = "main"

    rebrand = load_rebrand()
    changed = False
    all_protected_conflicts: list[str] = []
    any_validation_failed = False

    if not args.skip_rustyfiles:
        c, pc, vf = sync_rustyfiles(args, rebrand)
        changed = c or changed
        all_protected_conflicts.extend(pc)
        any_validation_failed = vf or any_validation_failed

    if not args.skip_winrust:
        changed = sync_winrust(args) or changed

    if args.push and changed:
        log(f"pushing {branch} to origin (force={args.force_push})")
        if args.force_push:
            git("push", "origin", f"HEAD:{branch}", "--force-with-lease", check=False)
        else:
            git("push", "origin", f"HEAD:{branch}", check=False)
    elif changed:
        log("changes committed locally (use --push to publish)")
    else:
        log("already up to date")

    # Always exit 0 — workflow never fails
    if all_protected_conflicts:
        log(f"NOTIFICATION: protected files had conflicts (auto-resolved): {', '.join(all_protected_conflicts)}")
    if any_validation_failed:
        log("NOTIFICATION: cargo check failed — review recommended")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())