#!/usr/bin/env -S uv run --script
"""Serial read-only real-site timing probes. Owns only WEBJIT_SESSION=speed; closes it per trial."""
import argparse
import json
import os
import subprocess
from pathlib import Path

GOALS = {
    "justice": "Go to https://www.justice.gov/ and Browse the list of Civil Division forms.",
    "macys": "Go to https://www.macys.com and browse the sale section for women. Report the title and URL of the page you reach and two visible category names. Read only; do not log in, add to cart, or change account state.",
    "rei": "Go to https://www.rei.com and browse hiking boots. Report the title and URL of the page you reach and two visible product names. Read only; do not log in, add to cart, or change account state.",
}
PROBES = {
    "justice": ("https://www.justice.gov/", 'link "Our Offices"'),
    "macys": ("https://www.macys.com", 'link "Sale"'),
    "rei": ("https://www.rei.com", 'link "Shop boots"'),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["run", "probes"])
    parser.add_argument("phase", choices=["before", "after"])
    parser.add_argument("--binary", type=Path, default=Path("target/release/webjit"))
    parser.add_argument("--sites", default=",".join(GOALS))
    args = parser.parse_args()
    binary = str(args.binary.resolve())
    env = dict(os.environ, WEBJIT_CDP="http://127.0.0.1:19222", WEBJIT_SESSION="speed",
               ANTHROPIC_MODEL="claude-sonnet-5-5", WEBJIT_NO_REGISTRY="1")
    output = Path("docs/evidence/speed-realsites")
    output.mkdir(parents=True, exist_ok=True)
    for site in args.sites.split(","):
        for trial in range(1, 4 if args.mode == "probes" else 2):
            prefix = f"{args.phase}-{site}"
            if args.mode == "run":
                commands = [(prefix, ["--verbose", "run", GOALS[site]])]
            else:
                url, target = PROBES[site]
                commands = [(f"{prefix}-probe-{trial}-open", ["open", url]),
                            (f"{prefix}-probe-{trial}-click", ["click", target])]
            try:
                for name, command in commands:
                    proc = subprocess.run([binary, "--profile", "--json", *command],
                                          env=env, capture_output=True, text=True, timeout=240)
                    # Redact credentials even if an upstream error echoes a request.
                    stdout, stderr = proc.stdout, proc.stderr
                    for key in ("ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"):
                        if env.get(key):
                            stdout = stdout.replace(env[key], "[redacted]")
                            stderr = stderr.replace(env[key], "[redacted]")
                    (output / f"{name}.json").write_text(stdout)
                    (output / f"{name}.profile.txt").write_text(stderr)
                    print(name, "exit", proc.returncode, flush=True)
                    if proc.returncode:
                        break
                    json.loads(stdout)  # Fail on an invalid measurement, retaining raw evidence.
            finally:
                subprocess.run([binary, "close"], env=env, capture_output=True, timeout=30)


if __name__ == "__main__":
    main()
