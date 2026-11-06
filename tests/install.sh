#!/bin/sh
# Hermetic installer regression: use the actual binary and a file:// release.
set -eu
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
binary=${1:?Usage: sh tests/install.sh /path/to/webjit}
case $(uname -s)/$(uname -m) in
    Linux/x86_64) target=x86_64-unknown-linux-musl ;;
    Linux/aarch64) target=aarch64-unknown-linux-musl ;;
    Darwin/arm64) target=aarch64-apple-darwin ;;
    *) printf 'Unsupported test host\n' >&2; exit 1 ;;
esac
mkdir -p "$repo/.local"
root=$(mktemp -d "$repo/.local/install-test.XXXXXXXX")
trap 'rm -rf "$root"' 0
trap 'exit 1' HUP INT TERM
mkdir -p "$root/package" "$root/releases/download/v0.1.0" "$root/releases/latest"
cp "$binary" "$root/package/webjit"
ln -s webjit "$root/package/wj"
cp "$repo/LICENSE" "$repo/README.md" "$root/package/"
archive=webjit-0.1.0-$target.tar.gz
release=$root/releases/download/v0.1.0
tar -czf "$release/$archive" -C "$root/package" webjit wj LICENSE README.md
if command -v sha256sum >/dev/null 2>&1; then
    digest=$(sha256sum < "$release/$archive" | awk '{print $1}')
else
    digest=$(shasum -a 256 < "$release/$archive" | awk '{print $1}')
fi
printf '%s  %s\n' "$digest" "$archive" > "$release/SHA256SUMS"
ln -s ../download/v0.1.0 "$root/releases/latest/download"
export WEBJIT_RELEASE_BASE="file://$root/releases"
export WEBJIT_INSTALL_DIR="$root/fresh bin"
unset WEBJIT_VERSION
sh "$repo/install.sh"
"$WEBJIT_INSTALL_DIR/webjit" --version
"$WEBJIT_INSTALL_DIR/wj" --version
cmp "$binary" "$WEBJIT_INSTALL_DIR/webjit"
cmp "$binary" "$WEBJIT_INSTALL_DIR/wj"

# Exercise the pinned URL and replacement of an existing installation.
WEBJIT_VERSION=v0.1.0 sh "$repo/install.sh"
printf 'corrupt archive\n' > "$release/$archive"
if WEBJIT_VERSION=0.1.0 sh "$repo/install.sh" > "$root/rejected.log" 2>&1; then
    printf 'FAIL: corrupt archive was accepted\n' >&2
    exit 1
fi
cat "$root/rejected.log"
case $(cat "$root/rejected.log") in
    *'SHA256 mismatch'*) ;;
    *) printf 'FAIL: corruption did not reach checksum verification\n' >&2; exit 1 ;;
esac
cmp "$binary" "$WEBJIT_INSTALL_DIR/webjit"
cmp "$binary" "$WEBJIT_INSTALL_DIR/wj"
if WEBJIT_INSTALL_DIR="$root/rejected" sh "$repo/install.sh" > "$root/rejected.log" 2>&1; then
    printf 'FAIL: corrupt archive was accepted for a fresh install\n' >&2
    exit 1
fi
[ ! -e "$root/rejected" ]
printf 'PASS: latest, pinned, aliases, spaces, checksum rejection, previous installation preserved\n'
