# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=0.79,<1"]
# ///
"""Recover malformed judge responses without rerunning tasks or valid grades.

Run only after primary judge processes for the selected arms have exited. Every original row and
retry is retained. Calls use the unchanged judge_row implementation and prompts;
valid cells from a retry are adopted only where the original cell was ungraded.
"""
import argparse
import copy
import json
import os
from pathlib import Path

from judge import judge_row
from harness import tag_ineligible


def recover(original, retry):
    row = copy.deepcopy(original)
    for key in ("judge_a", "judge_b"):
        if original[key]["status"] == "ungraded" and retry[key]["status"] == "graded":
            row[key] = retry[key]
            if key == "judge_b":
                row["judge_stages"] = retry["judge_stages"]
    row["judge_retry_count"] = original.get("judge_retry_count", 0) + 1
    return tag_ineligible(row)


def main():
    import anthropic
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--mode", choices=("both", "off", "on"), default="both")
    args = parser.parse_args()
    modes = ("off", "on") if args.mode == "both" else (args.mode,)
    auth = ({"api_key": os.environ["ANTHROPIC_API_KEY"], "auth_token": None}
            if os.environ.get("ANTHROPIC_API_KEY") else
            {"api_key": None, "auth_token": os.environ.get("ANTHROPIC_AUTH_TOKEN")})
    with anthropic.Anthropic(**auth, max_retries=0, timeout=180) as client:
        for repeat in (1, 2):
            for mode in modes:
                path = args.directory / f"{mode}-r{repeat}.judged.jsonl"
                if not path.exists():
                    continue
                original_text = path.read_text()
                rows = [json.loads(line) for line in original_text.splitlines()]
                if not any(r[j]["status"] == "ungraded" for r in rows for j in ("judge_a", "judge_b")):
                    continue
                backup = path.with_suffix(".original")
                if not backup.exists():
                    backup.write_text(original_text)
                audit = path.with_suffix(".retries.jsonl")
                for i, row in enumerate(rows):
                    while (row.get("judge_retry_count", 0) < 2 and
                           any(row[j]["status"] == "ungraded" for j in ("judge_a", "judge_b"))):
                        retry = judge_row(row, client)
                        with audit.open("a") as stream:
                            stream.write(json.dumps(retry, ensure_ascii=False) + "\n")
                            stream.flush()
                            os.fsync(stream.fileno())
                        row = recover(row, retry)
                        rows[i] = row
                        tmp = path.with_suffix(".tmp")
                        tmp.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows))
                        tmp.replace(path)
                        print(path.name, row["task"], row["judge_a"]["status"], row["judge_b"]["status"], flush=True)


if __name__ == "__main__":
    main()
