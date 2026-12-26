#!/bin/sh
# Marks a Roselet .deb as the successor of the "sshrust" package, so that installing it removes
# the old one instead of leaving both. cargo-packager has no setting for these fields.
#   sh scripts/deb-replaces-sshrust.sh dist/roselet_*.deb
set -eu
deb="$1"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
dpkg-deb -R "$deb" "$work/pkg"
sed -i '/^Package:/a Provides: sshrust\nConflicts: sshrust\nReplaces: sshrust' "$work/pkg/DEBIAN/control"
dpkg-deb --root-owner-group -Zxz -b "$work/pkg" "$work/new.deb"
mv "$work/new.deb" "$deb"
dpkg-deb -f "$deb" Package Version Conflicts Replaces
