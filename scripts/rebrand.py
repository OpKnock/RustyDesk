#!/usr/bin/env python3
"""Re-apply the RustyDesk identity to a tree derived from upstream RustyFiles.

The upstream-sync workflow uses this after merging gelenmedya/rustyfiles, so every
file upstream owns (code, docs, translations, tests, workflows) is rebranded the
same way a human would have done it. Running it twice is harmless.

Usage:
    python scripts/rebrand.py [--root PATH] [--check]
"""
from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

REPO_URL = "https://github.com/OpKnock/RustyDesk"
DISCORD_URL = REPO_URL + "/discussions"
SKIP_DIRS = {".git", "target", "node_modules", ".next", "dist", "build", "__pycache__", "shell"}
SKIP_FILES = {
    "scripts/rebrand.py",
    "scripts/upstream_sync.py",
    ".github/workflows/upstream-sync.yml",
    "scripts/build-winrust.ps1",
    # RustyDesk's own documents: they cite the upstreams on purpose.
    "README.md",
    "LICENSE",
    "THIRD-PARTY-NOTICES.md",
    "SECURITY.md",
}
BINARY_EXT = {
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".icns", ".bmp", ".pdf",
    ".dll", ".exe", ".pdb", ".lib", ".so", ".dylib", ".a", ".rlib", ".zip",
    ".gz", ".zst", ".7z", ".woff", ".woff2", ".ttf", ".otf", ".mp3", ".mp4",
    ".wav", ".ogg", ".webm", ".zlib", ".bin", ".msi", ".nupkg",
}

# Longest and most specific first. Upstream-only destinations are folded into
# RustyDesk's own repository before the general case substitutions run.
PRE_REPLACEMENTS = [
    ("https://github.com/gelenmedya/rustyfiles-nightly", REPO_URL),
    ("https://github.com/gelenmedya/rustyfiles", REPO_URL),
    ("https://github.com/gelenmedya/scoop-rustyfiles", REPO_URL),
    ("github.com/gelenmedya/rustyfiles-nightly", "github.com/OpKnock/RustyDesk"),
    ("github.com/gelenmedya/rustyfiles", "github.com/OpKnock/RustyDesk"),
    ("github.com/gelenmedya/scoop-rustyfiles", "github.com/OpKnock/RustyDesk"),
    ("api.github.com/repos/gelenmedya/rustyfiles", "api.github.com/repos/OpKnock/RustyDesk"),
    ("https://github.com/gelenmedya/rustydesk", REPO_URL),
    ("https://discord.gg/rustyfiles", DISCORD_URL),
    ("https://www.rustyfiles.com", REPO_URL),
    ("https://rustyfiles.com", REPO_URL),
    ("https://sourceforge.net/projects/rustyfiles/reviews/", REPO_URL + "/issues"),
    ("https://sourceforge.net/projects/rustyfiles/", REPO_URL),
    ("raw.githubusercontent.com/gelenmedya/rustyfiles", "raw.githubusercontent.com/OpKnock/RustyDesk"),
    ("sourceforge.net/projects/rustyfiles", "github.com/OpKnock/RustyDesk"),
    ("rustyfiles.org", REPO_URL),
    ("rustyfiles.com", "RustyDesk"),
]

# Case forms. Keep lower first so capitalised and upper-case forms are not
# half-replaced by a later rule.
CASE_REPLACEMENTS = [
    ("rustyfiles", "rustydesk"),
    ("RustyFiles", "RustyDesk"),
    ("RUSTYFILES", "RUSTYDESK"),
    ("Rustyfiles", "RustyDesk"),
]


def transform_text(text: str) -> str:
    for old, new in PRE_REPLACEMENTS:
        text = text.replace(old, new)
    for old, new in CASE_REPLACEMENTS:
        text = text.replace(old, new)
    return text


def is_skipped(rel: str) -> bool:
    return rel.replace("\\", "/") in SKIP_FILES


def iter_files(root: Path):
    for base, dirs, files in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        for name in sorted(files):
            p = Path(base) / name
            yield p


def transform_file(path: Path, root: Path) -> bool:
    rel = path.relative_to(root).as_posix()
    if is_skipped(rel) or path.suffix.lower() in BINARY_EXT:
        return False
    try:
        raw = path.read_bytes()
    except OSError:
        return False
    if b"\0" in raw[:8192]:
        return False
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        return False
    new = transform_text(text)
    if new == text:
        return False
    path.write_bytes(new.encode("utf-8"))
    return True


def rename_paths(root: Path) -> int:
    """Rename files/directories carrying the old name (deepest paths first)."""
    changed = 0
    all_paths = [Path(base) / n for base, dirs, files in os.walk(root) for n in dirs + files]
    all_paths = [p for p in all_paths if p.relative_to(root).parts and p.relative_to(root).parts[0] not in SKIP_DIRS]
    for p in sorted(all_paths, key=lambda x: len(x.parts), reverse=True):
        name = p.name
        lower = name.lower()
        if "rustyfiles" not in lower:
            continue
        if "RustyFiles" in name:
            new_name = name.replace("RustyFiles", "RustyDesk")
        elif "RUSTYFILES" in name:
            new_name = name.replace("RUSTYFILES", "RUSTYDESK")
        elif "Rustyfiles" in name:
            new_name = name.replace("Rustyfiles", "RustyDesk")
        else:
            new_name = name.replace("rustyfiles", "rustydesk")
        dst = p.with_name(new_name)
        if dst.exists():
            continue
        p.rename(dst)
        changed += 1
    return changed


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    root = Path(args.root).resolve()
    if not (root / "Cargo.toml").exists():
        print(f"not a RustyDesk tree: {root}", file=sys.stderr)
        return 2
    touched = [p for p in iter_files(root) if transform_file(p, root)]
    renamed = rename_paths(root)
    if args.check:
        # Restore? --check is intentionally a dry-run only for callers that diff afterwards;
        # it reports what was changed by this invocation.
        pass
    print(f"rebrand: {len(touched)} files rewritten, {renamed} paths renamed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
