#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""One-time offline correction of MCP text DEOPT accounting; no agent calls."""
import hashlib
import inspect
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "bench"))
import reliability

artifacts = Path(__file__).resolve().parent
path = artifacts.with_suffix(".jsonl")
original = artifacts / "original-results.jsonl"
if not original.exists():
    original.write_bytes(path.read_bytes())
rows = reliability.measure.read_rows(original)
source = inspect.getsource(reliability.deopts)
transcripts = {}
for row in rows:
    raw = ROOT / row["stdout"]
    if row["arm"] == "webjit":
        row["deopts"] = reliability.deopts(raw)
        transcripts[row["stdout"]] = hashlib.sha256(raw.read_bytes()).hexdigest()
# Assert that this accounting correction cannot change scores, costs or timings.
for before, after in zip(reliability.measure.read_rows(original), rows, strict=True):
    assert {k: v for k, v in before.items() if k != "deopts"} == {
        k: v for k, v in after.items() if k != "deopts"}
path.write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows))
(artifacts / "deopts-recount.json").write_text(json.dumps(dict(
    method="Offline count of MCP DEOPT tool results and structured JSON counters; no agent reruns",
    original_results_sha256=hashlib.sha256(original.read_bytes()).hexdigest(),
    results_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
    extractor=source, extractor_sha256=hashlib.sha256(source.encode()).hexdigest(),
    transcript_sha256=transcripts), indent=2) + "\n")
print(f"Recounted {len(rows)} rows; {sum(r.get('deopts') or 0 for r in rows)} deopts")
