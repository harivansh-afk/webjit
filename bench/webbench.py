#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["huggingface_hub>=0.30,<2"]
# ///
"""Sample 40 distinct starting URLs from Halluminate/WebBench READ (MIT)."""

import csv
import json
import random
from pathlib import Path

from huggingface_hub import hf_hub_download


def main():
    path = hf_hub_download(
        "Halluminate/WebBench",
        "webbenchfinal.csv",
        repo_type="dataset",
        revision="48b35267b72544a6cc7fb13fab4ad947be22c3b0",
    )
    with Path(path).open() as stream:
        rows = list(csv.DictReader(stream))
    random.Random(7).shuffle(rows)
    seen, tasks = set(), []
    for row in rows:
        url = row["Starting URL"].rstrip("/")
        if row["Category"] != "READ" or url in seen:
            continue
        seen.add(url)
        tasks.append(
            {
                "id": f"webbench-{row['ID']}",
                "task_id": row["ID"],
                "goal": f"Go to {url} and {row['Task']}",
                "website": url,
                "level": "read",
                "reference_length": None,
            }
        )
        if len(tasks) == 40:
            break
    if len(tasks) != 40:
        raise ValueError("fewer than 40 distinct READ starting URLs")
    output = Path(__file__).with_name("webbench-read-tasks.json")
    output.write_text(json.dumps(tasks, indent=2, ensure_ascii=False) + "\n")
    print(f"Wrote {output}")


if __name__ == "__main__":
    main()
