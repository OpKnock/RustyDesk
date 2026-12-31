#!/usr/bin/env bash
# Builds an RPM of rustydesk from this tree, for the machine it runs on (x86_64 or aarch64).
# Usage: packaging/linux/build-rpm.sh
# Output: target/linux-rpm/rpmbuild/RPMS/<arch>/rustydesk-<version>-1[.dist].<arch>.rpm
#
# Needs rpmbuild (package rpm-build on Fedora/RHEL) and a working cargo release build.
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
cd "$ROOT"

VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
# RPM orders a pre-release before the final release with '~' (1.3.0~beta.1 < 1.3.0).
RPMVER="${VER/-/\~}"

cargo build --release --locked -p rf-app --bin rustydesk

TOP="$ROOT/target/linux-rpm/rpmbuild"
rm -rf "$TOP"
mkdir -p "$TOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
install -m 755 target/release/rustydesk "$TOP/SOURCES/rustydesk"
install -m 644 packaging/linux/rustydesk.desktop "$TOP/SOURCES/rustydesk.desktop"
install -m 644 crates/rf-app/assets/rustydesk.png "$TOP/SOURCES/rustydesk.png"
install -m 644 crates/rf-app/assets/rustydesk.svg "$TOP/SOURCES/rustydesk.svg"
install -m 644 packaging/linux/copyright "$TOP/SOURCES/copyright"
cp packaging/linux/rustydesk.spec "$TOP/SPECS/rustydesk.spec"

RPMBUILD_EXTRA=()
if [ -n "${RPM_DIST:-}" ]; then
  RPMBUILD_EXTRA=(--define "dist $RPM_DIST")
fi
rpmbuild -bb \
  --define "_topdir $TOP" \
  --define "rfver $RPMVER" \
  "${RPMBUILD_EXTRA[@]}" \
  "$TOP/SPECS/rustydesk.spec"

find "$TOP/RPMS" -name '*.rpm' -print
