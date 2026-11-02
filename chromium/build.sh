#!/usr/bin/env bash
# Run under nohup in a detached session; all status files are safe to inspect.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
date -u +%FT%TZ > /tmp/chromium-agent-build.started
git rev-parse HEAD > /tmp/chromium-agent-build.commit
start=$(date +%s)
rm -f /tmp/chromium-agent-build.exit /tmp/chromium-agent-build.finished /tmp/chromium-agent-build.seconds
nix build .#chromium-agent -L --keep-going 2>&1 | tee /tmp/chromium-agent-build.log
status=${PIPESTATUS[0]}
end=$(date +%s)
printf '%s\n' "$status" > /tmp/chromium-agent-build.exit
printf '%s\n' "$((end-start))" > /tmp/chromium-agent-build.seconds
date -u +%FT%TZ > /tmp/chromium-agent-build.finished
if ((status == 0)); then
  readlink -f result > /tmp/chromium-agent-build.output
fi
exit "$status"
