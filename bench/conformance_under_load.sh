#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export XDG_DATA_HOME="$PWD/.local/data" XDG_STATE_HOME="$PWD/.local/state" XDG_RUNTIME_DIR="$PWD/.local/run"
mkdir -p "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR" .local/determinism
cargo build --release
cargo test --release --test conformance --no-run --message-format=json > .local/determinism/build-artifacts.jsonl
# Execute the exact Cargo-built test artifact. Invoking Cargo inside the load
# loop can rerun the Git-version build script and relink the CLI on every pass.
test_binary=$(uv run python -c '
import json, sys
artifacts = [json.loads(line) for line in sys.stdin]
print(next(a["executable"] for a in artifacts
           if a.get("reason") == "compiler-artifact"
           and a["target"]["name"] == "conformance" and a.get("executable")))
' < .local/determinism/build-artifacts.jsonl)
workers=()
cleanup() {
  for pid in "${workers[@]}"; do kill "$pid" 2>/dev/null || true; done
  for pid in "${workers[@]}"; do wait "$pid" 2>/dev/null || true; done
}
trap cleanup EXIT
trap 'exit 130' INT TERM
cores=$(nproc)
for ((core=0; core<cores; core++)); do
  (while :; do :; done) &
  workers+=("$!")
done
runs=${1:-5}
[[ "$runs" =~ ^[1-9][0-9]*$ ]] || { echo "Usage: $0 [positive run count]" >&2; exit 2; }
for ((iteration=1; iteration<=runs; iteration++)); do
  echo "Conformance under load: $iteration/$runs, $cores CPU workers; $(cat /proc/loadavg)"
  uv run --no-project python tests/conformance.py --binary "$test_binary" --threads 8 --artifacts ".local/determinism/iteration-$iteration" 2>&1 | tee ".local/determinism/load-$iteration.log"
done
