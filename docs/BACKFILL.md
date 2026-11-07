# Warm the atlas from browser history

`webjit backfill` is an explicit, local Rust pass. It never calls a model, sends
history to a service, runs on installation, or runs from the prompt hook.
It visits the selected sites, which make ordinary GET requests to their servers.

```sh
webjit backfill plan                         # inspect before visiting
webjit backfill --sites 50 --since 90d --budget 10m
webjit backfill plan --profile '/path/to/Default'
webjit backfill --profile '/path/to/History' --deny example.com,private.org
webjit backfill --deny-list ./backfill-deny.txt --deadline 12s --concurrency 2
webjit doctor                               # last run and retained counts
```

The default reads each installed Chrome, Chromium, Brave and Edge profile on
Linux (`$XDG_CONFIG_HOME`, normally `~/.config`) or macOS
(`~/Library/Application Support`). It uses `Local State`'s selected profile,
falling back to `Default`. `--profile` selects one profile directory or History
file. A private temporary copy includes the WAL so running Chrome's committed
recent visits are visible; webjit never opens the original database with SQLite.
Counts come from visits within `--since`, with score
`visits / (1 + days_since_last_visit / 30)`. Domains use the bundled public suffix
list, including private suffixes. Subdomains merge; the busiest origin supplies
the root and its most visited safe URL. Ties are deterministic.

IP literals, local/private names, credentials, authentication/account/checkout
URLs and the existing denied-operation filter are excluded. `--deny` and
`--deny-list` contain hostnames, including all their subdomains; the file accepts
one hostname per line and `#` comments. The same policy checks redirects,
subrequests and seed candidates. `plan` opens no browser and modifies no atlas.

Attached Chrome gets fresh background tabs with its own cookies. Other tabs are
never adopted, selected or closed. Without attachment, a new owned browser starts
headless; a live headed owned browser is preserved and requires an explicit
`--cdp` to reuse it. Each site gets one tab, sequentially loading its root and
most visited URL if different. No URL already completed for that site is repeated
on resume. There is only one active visit job per host. Platform expansion may
make additional sequential static GETs to that host. No form controls are used;
request interception blocks non-GET, denied and off-site document requests.
Service-worker bypass, disabled workers/WebSockets and blocked popups keep the
pass bounded. This can reduce the data exposed by sites that require those APIs.

Each settled, successful, unblocked page runs the inline SDK compiler, hydration
and JSON-LD collection, passive platform fingerprint and graph observation.
Direct root-to-path transitions carry `backfill_get` evidence; no clicks are
invented. Recognized platforms also use the existing read-only graph seed with
at most eight GET attempts and the remaining site deadline. An existing shared
static seed is reused. These shapes can help other positively fingerprinted
hosts; a seed does not guarantee every platform/version exposes useful routes.

Defaults are 12 seconds per site, two tabs and ten minutes total. Separate Rust
worker processes make compilation killable at the deadline; the parent closes
its tabs. Atlas writers publish atomically under existing locks. The private
`backfill/manifest.json` under webjit's state directory checkpoints completed
URLs and done/failed/partial/skipped outcomes. Rerunning skips done sites, retries
incomplete work and continues budget-skipped sites. One backfill runs at a time.
Remove/archive the manifest to intentionally start over. Report counts describe
retained unique SDK/source functions, extracted source records, and graph types
and transitions; diagnostics and partial results remain explicit. For timing
profiling, put the existing flag before the subcommand: `webjit --profile backfill`.

Verification and the paired six-site brief measurements are in
[BACKFILL-LIVE.txt](BACKFILL-LIVE.txt). A cold `look` already compiles inline, so
warming is not expected to increase every brief. The measurement compares fresh
cold data directories against the backfilled directory, without carrying cold
look artifacts into the warm run.
