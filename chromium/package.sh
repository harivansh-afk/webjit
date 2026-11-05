#!/usr/bin/env bash
# Produce local release artifacts. Never publish or rebuild Chromium.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
base_url=""
if [[ $# -gt 0 ]]; then
  [[ $# == 2 && $1 == --base-url ]] || { echo 'Usage: chromium/package.sh [--base-url URL]' >&2; exit 2; }
  base_url=${2%/}
fi
version=$(cat chromium/version)
package='.#packages.aarch64-linux.chromium-agent'
browser_path=$(nix eval --raw "$package.outPath")
actual_version=$(nix eval --raw "$package.version")
[[ $actual_version == "$version" ]] || { echo "Version mismatch: chromium/version=$version, flake=$actual_version" >&2; exit 1; }
[[ -x $browser_path/bin/chromium ]] || { echo "Patched Chromium is not in the store: $browser_path. Refusing to rebuild it." >&2; exit 1; }
mkdir -p dist
bundle=''
cached=/tmp/webjit-chromium-bundle
if [[ -e $cached ]]; then
  cached_path=$(readlink -f "$cached")
  drv=$(nix-store -q --deriver "$cached_path")
  if [[ $drv != unknown-deriver ]] && nix derivation show "$drv" | jq -e --arg entry "$browser_path/bin/chromium" '(.derivations // .) | to_entries[0].value.env.buildCommand | contains("entrypoint s 555 0 0 " + $entry)' >/dev/null; then
    bundle=$cached_path
    echo "Reusing $bundle (entrypoint matches $browser_path)" >&2
  fi
fi
if [[ -z $bundle ]]; then
  nix bundle --bundler github:ralismark/nix-appimage "$package" --out-link dist/.chromium-bundle
  bundle=$(readlink -f dist/.chromium-bundle)
fi
asset="webjit-chromium-$version-aarch64-linux.AppImage"
cp --reflink=auto "$bundle" "dist/$asset.tmp"
chmod 755 "dist/$asset.tmp"
mv "dist/$asset.tmp" "dist/$asset"
sha=$(sha256sum "dist/$asset" | cut -d ' ' -f1)
if [[ -n $base_url ]]; then
  url="$base_url/$asset"
else
  url="file://$(realpath "dist/$asset")"
fi
jq -n --arg version "$version" --arg url "$url" --arg sha "$sha" \
  '{chromium:$version,assets:{"aarch64-linux":{url:$url,sha256:$sha,kind:"appimage",args:["--no-sandbox"]}}}' > dist/manifest.json.tmp
mv dist/manifest.json.tmp dist/manifest.json
echo "Created dist/$asset and dist/manifest.json; nothing published."
