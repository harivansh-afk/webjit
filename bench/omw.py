#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["huggingface_hub>=0.30,<2"]
# ///
"""Sample Online-Mind2Web (CC BY 4.0), ten tasks per reference-length tier."""

import argparse
import json
import random
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parent
# Public redistribution of the HF dataset; pinned because the upstream dataset is gated.
MIRROR = "https://raw.githubusercontent.com/browserbase/stagehand/06289148e4193d67371f07bd80a58e3268520260/packages/evals/datasets/onlineMind2Web/onlineMind2Web.jsonl"


def level(length):
    return "easy" if length <= 5 else "medium" if length <= 10 else "hard"


def sample(rows, seed=7):
    rng = random.Random(seed)
    result = []
    for tier in ("easy", "medium", "hard"):
        pool = sorted(
            (r for r in rows if level(r["reference_length"]) == tier),
            key=lambda r: r["task_id"],
        )
        for row in rng.sample(pool, 10):
            result.append(
                {
                    "id": row["task_id"],
                    "task_id": row["task_id"],
                    "goal": f"Go to {row['website']} and {row['confirmed_task']}",
                    "website": row["website"],
                    "level": tier,
                    "reference_length": row["reference_length"],
                }
            )
    return result


def official_easy(rows):
    return [
        {
            "id": r["task_id"],
            "task_id": r["task_id"],
            "goal": f"Go to {r['website']} and {r['confirmed_task']}",
            "website": r["website"],
            "level": "easy",
            "reference_length": r["reference_length"],
        }
        for r in sorted(rows, key=lambda r: r["task_id"])
        if r["level"].casefold() == "easy"
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="validate the checked-in sample without network or writes",
    )
    parser.add_argument(
        "--mirror",
        action="store_true",
        help="use the pinned public Stagehand redistribution when HF access is unavailable",
    )
    args = parser.parse_args()
    output = ROOT / "omw-tasks.json"
    if args.dry_run:
        rows = json.loads(output.read_text())
        assert len({r["id"] for r in rows}) == 30
        assert all(
            sum(r["level"] == t for r in rows) == 10 for t in ("easy", "medium", "hard")
        )
        assert all(level(r["reference_length"]) == r["level"] for r in rows)
        print("30 tasks: 10 easy / 10 medium / 10 hard; seed 7; sample valid")
        return
    if args.mirror:
        with urlopen(MIRROR, timeout=60) as response:
            rows = [json.loads(line) for line in response.read().decode().splitlines()]
        source = MIRROR
    else:
        from huggingface_hub import hf_hub_download

        source = "osunlp/Online-Mind2Web"
        rows = json.loads(
            Path(
                hf_hub_download(source, "Online_Mind2Web.json", repo_type="dataset")
            ).read_text()
        )
    (ROOT / "omw-easy.json").write_text(
        json.dumps(official_easy(rows), indent=2, ensure_ascii=False) + "\n"
    )
    print(f"Official Easy split: {len(official_easy(rows))} tasks")
    output.write_text(json.dumps(sample(rows), indent=2, ensure_ascii=False) + "\n")
    (ROOT / "omw-source.json").write_text(
        json.dumps(
            {
                "dataset": "osunlp/Online-Mind2Web",
                "license": "CC BY 4.0",
                "attribution": "Tianci Xue et al., Online-Mind2Web, https://arxiv.org/abs/2504.01382",
                "source": source,
                "easy_selection": "all rows with official level Easy, sorted task_id; omw-easy.json",
                "seed": 7,
                "sampling": "sort task_id, random.Random(7), ten per tier in easy/medium/hard order",
            },
            indent=2,
        )
        + "\n"
    )
    print(f"Wrote {output}")


if __name__ == "__main__":
    main()
