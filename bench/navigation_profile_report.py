#!/usr/bin/env -S uv run --script
"""Aggregate the final model-free probes; retain failed attempts in denominators."""
from result_compat import loads as load_result_json
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = ROOT / "docs/evidence/speed-realsites"


def main():
    output = {}
    for site in ("justice", "bgg", "macys"):
        output[site] = {}
        for phase in ("before", "after"):
            directory = "navigation-handoff" + ("-bgg-browse" if site == "bgg" else "")
            if phase == "after":
                directory += "-final-spa"
            records = load_result_json((EVIDENCE / directory / "summary.json").read_text())
            output[site][phase] = {"source": directory + "/summary.json"}
            for kind in ("open", "click"):
                data = [r for r in records if r["site"] == site and r["phase"] == phase and r["kind"] == kind]
                successful = [r for r in data if r["returncode"] == 0]
                def median(values):
                    return round(statistics.median(values), 3) if values else None
                keys = {k for r in successful for k in r["profile"]}
                profile = {key: median([r["profile"][key]["sum_ms"] for r in successful if key in r["profile"]]) for key in sorted(keys)}
                # Wait categories absent from a successful span consumed no wait time.
                for key in ("document", "network", "mutation", "frames"):
                    profile["settle." + key] = median([r["profile"].get("settle." + key, {}).get("sum_ms", 0) for r in successful])
                output[site][phase][kind] = {
                    "attempts": len(data), "command_successes": len(successful),
                    "quiet_true": sum(r["result"].get("quiet") is True for r in successful),
                    "median_success_wall_ms": median([r["wall_ms"] for r in successful]),
                    "median_profile_ms": profile,
                    "failed_trials": [r["trial"] for r in data if r["returncode"]],
                    "targets": [r.get("target") for r in data if r.get("target")],
                }
    (EVIDENCE / "navigation-handoff-summary.json").write_text(json.dumps(output, indent=2) + "\n")
    for site, phases in output.items():
        print(site, {phase: {kind: {"settle_ms": v[kind]["median_profile_ms"].get("settle"),
                                   "ok": v[kind]["command_successes"], "quiet": v[kind]["quiet_true"]}
                           for kind in ("open", "click")} for phase, v in phases.items()})


if __name__ == "__main__":
    main()
