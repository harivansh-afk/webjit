#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
build_prefix=/tmp/chromium-agent-build-4
date -u +%FT%TZ > "$build_prefix.started"
git rev-parse HEAD > "$build_prefix.commit"
start=$(date +%s)
rm -f "$build_prefix.exit" "$build_prefix.finished" "$build_prefix.seconds" "$build_prefix.output"
nix build .#chromium-agent-act -L --keep-going --out-link result-act 2>&1 | tee "$build_prefix.log"
status=${PIPESTATUS[0]}
printf '%s\n' "$(($(date +%s)-start))" > "$build_prefix.seconds"
date -u +%FT%TZ > "$build_prefix.finished"
if ((status == 0)); then readlink -f result-act > "$build_prefix.output"; fi
printf '%s\n' "$status" > "$build_prefix.exit.tmp"
mv "$build_prefix.exit.tmp" "$build_prefix.exit"
exit "$status"
