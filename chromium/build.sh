#!/usr/bin/env bash
# Run under nohup in a detached session; all status files are safe to inspect.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
build_prefix=${1:-/tmp/chromium-agent-build}
date -u +%FT%TZ > "$build_prefix.started"
git rev-parse HEAD > "$build_prefix.commit"
start=$(date +%s)
rm -f "$build_prefix.exit" "$build_prefix.finished" "$build_prefix.seconds" "$build_prefix.output"
nix build .#chromium-agent -L --keep-going 2>&1 | tee "$build_prefix.log"
status=${PIPESTATUS[0]}
end=$(date +%s)
printf '%s\n' "$((end-start))" > "$build_prefix.seconds"
date -u +%FT%TZ > "$build_prefix.finished"
if ((status == 0)); then
  readlink -f result > "$build_prefix.output"
fi
printf '%s\n' "$status" > "$build_prefix.exit.tmp"
mv "$build_prefix.exit.tmp" "$build_prefix.exit"
exit "$status"
