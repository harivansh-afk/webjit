#!/usr/bin/env -S uv run --script
"""Freeze official Easy held-out tasks, seed 23, without inspecting task contents."""
import hashlib
import json
import random
from pathlib import Path
from urllib.request import urlopen
from omw import MIRROR

root = Path(__file__).resolve().parent
excluded = {r["id"] for r in json.loads((root / "omw-tasks.json").read_text())}
data = urlopen(MIRROR, timeout=60).read()
rows = [json.loads(line) for line in data.decode().splitlines()]
pool = sorted((r for r in rows if str(r["level"]).lower() == "easy" and r["task_id"] not in excluded),
              key=lambda r: r["task_id"])
picked = random.Random(23).sample(pool, 10)
tasks = [{"id":r["task_id"], "task_id":r["task_id"],
          "goal":f"Go to {r['website']} and {r['confirmed_task']}",
          "website":r["website"], "level":"easy", "reference_length":r["reference_length"]}
         for r in picked]
(root / "omw-easy-heldout-23.json").write_text(json.dumps(tasks, indent=2)+"\n")
out = root.parent / "docs/evidence/read-settle"
out.mkdir(parents=True, exist_ok=True)
(out / "sampling.json").write_text(json.dumps(dict(
    mirror=MIRROR, sha256=hashlib.sha256(data).hexdigest(), seed=23,
    sampling="official level lowercased == easy; exclude all tuned ids; sort task_id; random.Random(23).sample(pool,10)",
    pool_size=len(pool), excluded=sorted(excluded), ids=[r["id"] for r in tasks]),indent=2)+"\n")
print(f"Frozen 10 held-out tasks from {len(pool)} official Easy tasks.")
