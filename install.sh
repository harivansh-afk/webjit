#!/bin/sh
# Install a checksum-verified GitHub release. No root or package manager needed.
set -eu

fail() { printf 'webjit: %s\n' "$*" >&2; exit 1; }
for tool in curl tar awk install; do
    command -v "$tool" >/dev/null 2>&1 || fail "missing $tool; install it and retry"
done
if command -v sha256sum >/dev/null 2>&1; then
    checksum=sha256sum
elif command -v shasum >/dev/null 2>&1; then
    checksum='shasum -a 256'
else
    fail 'missing SHA256 tool; install sha256sum or shasum and retry'
fi

case $(uname -s)/$(uname -m) in
    Linux/x86_64|Linux/amd64) target=x86_64-unknown-linux-musl ;;
    Linux/aarch64|Linux/arm64) target=aarch64-unknown-linux-musl ;;
    Darwin/arm64|Darwin/aarch64) target=aarch64-apple-darwin ;;
    *) fail 'unsupported OS/architecture; use cargo install or Nix (see README.md)' ;;
esac

base=${WEBJIT_RELEASE_BASE:-https://github.com/harivansh-afk/webjit/releases}
base=${base%/}
version=${WEBJIT_VERSION:-latest}
if [ "$version" = latest ]; then
    url=$base/latest/download
else
    version=${version#v}
    case $version in
        ''|*[!A-Za-z0-9.+-]*) fail 'invalid WEBJIT_VERSION; use a release version such as 0.1.0' ;;
    esac
    url=$base/download/v$version
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/webjit-install.XXXXXXXX")
trap 'rm -rf "$tmp"' 0
trap 'exit 1' HUP INT TERM
download() {
    curl --fail --silent --show-error --location --retry 3 --connect-timeout 20 --max-time 300 \
        "$url/$1" -o "$tmp/$1" || fail "download failed: $url/$1; check WEBJIT_VERSION and release availability, then retry"
}
download SHA256SUMS
# Resolve latest from the checksummed asset name, without a GitHub API request.
entry=$(awk -v suffix="-$target.tar.gz" '
    NF == 2 && $2 ~ /^webjit-/ && substr($2, length($2) - length(suffix) + 1) == suffix { print }
' "$tmp/SHA256SUMS")
[ "$(printf '%s\n' "$entry" | awk 'NF { n++ } END { print n+0 }')" -eq 1 ] ||
    fail "release has no unique $target asset; check WEBJIT_VERSION or use cargo install"
read -r expected archive <<EOF
$entry
EOF
case $expected in ''|*[!0-9a-fA-F]*) fail 'invalid SHA256SUMS; retry the download' ;; esac
[ "${#expected}" -eq 64 ] || fail 'invalid SHA256SUMS; retry the download'
case $archive in *[!A-Za-z0-9._+-]*) fail 'invalid release filename; retry the download' ;; esac
if [ "$version" != latest ]; then
    [ "$archive" = "webjit-$version-$target.tar.gz" ] || fail 'release filename does not match WEBJIT_VERSION'
fi
printf 'Downloading %s\n' "$archive"
download "$archive"
actual=$($checksum < "$tmp/$archive" | awk '{ print $1 }')
[ "$(printf '%s' "$actual" | tr 'A-F' 'a-f')" = "$(printf '%s' "$expected" | tr 'A-F' 'a-f')" ] ||
    fail 'SHA256 mismatch; nothing installed. Retry or check the release assets'
printf 'SHA256 verified: %s\n' "$archive"
tar -xzf "$tmp/$archive" -C "$tmp" webjit wj LICENSE README.md
[ -f "$tmp/webjit" ] && [ -f "$tmp/wj" ] || fail 'release is missing webjit or wj; check the release assets'
destination=${WEBJIT_INSTALL_DIR:-$HOME/.local/bin}
mkdir -p "$destination"
install -m 755 "$tmp/webjit" "$destination/webjit"
install -m 755 "$tmp/wj" "$destination/wj"
printf 'Installed webjit and wj to %s\n' "$destination"
case :$PATH: in
    *:"$destination":*) ;;
    *) printf 'Add %s to your PATH, then open a new shell.\n' "$destination" ;;
esac
printf '\nNext steps:\n  webjit doctor\n  claude mcp add webjit -- webjit mcp\n'
