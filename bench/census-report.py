# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Deterministic, offline report from the Rust census. uv run bench/census-report.py"""
import collections
import datetime
import json
import statistics
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "bench/results/census"
rows = [json.loads(line) for line in (OUT / "sites.jsonl").read_text().splitlines()]
run = json.loads((OUT / "run.json").read_text())
suites = {suite: [r for r in rows if r["suite"] == suite] for suite in ("omw-easy", "tasks")}
expected = {(suite, t["id"]) for suite, path in (("omw-easy", "omw-easy.json"), ("tasks", "tasks.json")) for t in json.loads((ROOT / "bench" / path).read_text())}
assert len(rows) == 113 and {(r["suite"], r["id"]) for r in rows} == expected
assert len(expected) == len(rows), "duplicate/missing task rows"
assert all(r["elapsed_ms"] <= 20000 for r in rows), "site budget exceeded"
assert all(len(src["sample"].encode()) <= 65539 for r in rows for src in r["sources"].values())
assert not any(r.get("cleanup_error") for r in rows), "browser context cleanup unconfirmed"
keys = list(rows[0]["sources"])
loaded = [r for r in rows if r["load_status"] == "loaded"]
unique = sorted({r["start_url"] for r in rows})
hosts = {urlsplit(u).hostname for u in unique}

def percent(n, d):
    return f"{n / d * 100:.1f}%" if d else "—"

def present(rs, key):
    return sum(bool(r["sources"][key]["present"]) for r in rs)

def rate(rs, key):
    return f"{present(rs, key)}/{len(rs)} ({percent(present(rs, key), len(rs))})"

def mean_coverage(rs, key):
    return statistics.mean(r["sources"][key]["coverage"]["fraction"] for r in rs) if rs else 0

def median_size(rs, key):
    sizes = [r["sources"][key]["bytes"] for r in rs if r["sources"][key]["present"]]
    return f"{statistics.median(sizes):,.0f}" if sizes else "—"

def coverage_cells(rs, key):
    cov = [r["sources"][key]["coverage"] for r in rs]
    return f"{100 * mean_coverage(rs, key):.1f}% | " + " | ".join(f"{sum(c[k] for c in cov)}/{len(rs)} ({percent(sum(c[k] for c in cov),len(rs))})" for k in ("any", "half", "all"))

summary = {"visits":len(rows), "unique_urls":len(unique), "hosts":len(hosts), "load_status":dict(collections.Counter(r["load_status"] for r in rows)), "sources":{}}
for key in keys:
    summary["sources"][key] = {"present":present(rows,key), "mean_fraction":mean_coverage(rows,key), "unique_urls_present":len({r["start_url"] for r in rows if r["sources"][key]["present"]}), "suites":{name:{"visits":len(rs),"present":present(rs,key),"mean_fraction":mean_coverage(rs,key)} for name,rs in suites.items()}}
(OUT / "summary.json").write_text(json.dumps(summary, indent=2)+"\n")

lines = ["# Start-page data-source census", "", f"Measured {datetime.datetime.fromtimestamp(run['started_unix'], datetime.UTC).isoformat()}; stock **{run['browser']['product']}**, {run['browser']['jsVersion']} JavaScript. **113/113 task visits completed**: 83 OMW easy and 30 local-suite tasks, representing **{len(unique)} exact start URLs on {len(hosts)} hosts**. Fresh incognito context/cache per task; at most four site tabs, no logins, clicks, submissions, models, or task execution. All work and context disposal bounded to 20 seconds per visit.", "", f"Load outcomes: **{len(loaded)} loaded normally**, " + ", ".join(f"**{n} {k}**" for k,n in sorted(summary['load_status'].items()) if k != 'loaded') + ". A completed visit is an attempted measurement, not successful access to the site's intended content. Every outcome and source error is retained in `sites.jsonl`.", "", "## Presence and sizes", "", "Presence means observed, parseable/useful content of that source, except hydration bootstrap scripts (which may be executable serialization rather than JSON), linked feeds (advertised URLs only), and JS hints (at least one matching literal). Empty JSON-LD or malformed blocks are retained with validity flags. Denominators include blocked/failed visits; absence is a lower bound when access or collection failed. Unique-URL presence is an OR across repeated visits, so it is also affected by repeat opportunities. Medians are bytes **conditional on presence**, not zeros for absent sources.", "", "| Source | OMW presence (83) | Tasks presence (30) | All visits (113) | Unique URLs | Median bytes OMW / Tasks |", "|---|---:|---:|---:|---:|---:|"]
for key in keys:
    n = summary["sources"][key]["unique_urls_present"]
    lines.append(f"| {key} | {rate(suites['omw-easy'],key)} | {rate(suites['tasks'],key)} | {rate(rows,key)} | {n}/{len(unique)} ({percent(n,len(unique))}) | {median_size(suites['omw-easy'],key)} / {median_size(suites['tasks'],key)} |")
lines += ["", "Size semantics: network = successfully decoded captured JSON body bytes, alongside separately recorded observed response counts/decoded event bytes; hydration/JSON-LD = serialized payload bytes; microdata/meta/forms/feeds = extracted JSON bytes; robots/sitemap/specs/well-known = bounded HTTP body bytes; DOM = UTF-8 `document.body.innerText`; accessibility = serialized full CDP AX reply, with semantic-text bytes separately recorded; JS = bytes scanned from up to three refetched bundles, not the endpoint-literal sample size. No cross-source byte sum is meaningful.", "", "## Answer-coverage proxy", "", "Strip all URLs from each goal, lowercase ASCII words and digit/version tokens, drop the fixed stopword/instruction list in `terms()` in the Rust example, then deduplicate/sort. This is a reproducible noun/number approximation, **not a POS tagger**: adjectives/remaining verbs can survive, inflections are not stemmed, and number words in the instruction list are dropped. Match exact tokens in the saved source sample, never substrings. No expected-answer fields or task keywords influence collection/sampling. Each source stores matched terms, denominator, fraction, and any/half/all booleans per task. Mean fraction is macro-averaged over all tasks in that suite (unavailable samples count zero). An empty term set counts zero, never full coverage.", "", "Samples: first 16 KiB per content item, first 64 KiB total per source; DOM and AX semantic text use first 64 KiB directly. Order is DOM order or stable request-ID order where possible; async probe completion order may vary. JS samples contain matched endpoint literals, so their lexical coverage measures routing hints rather than answers. AX samples omit role/ID/property boilerplate. Samples are deliberately task-independent and can miss relevant tail content."]
for name,rs in suites.items():
    lines += ["", f"### {name} ({len(rs)} tasks)", "", "| Source | Mean matched-term fraction | Any term | At least half | All terms |", "|---|---:|---:|---:|---:|"]
    lines += [f"| {key} | {coverage_cells(rs,key)} |" for key in keys]
lines += ["", "### Sensitivity: normally loaded visits only", "", "This removes detected challenge pages, HTTP failures, and navigation/snapshot failures. It does not prove the remaining pages are complete or genuine. Challenge detection is a title/first-1,500-character heuristic and can miss blocks or flag ordinary mentions of CAPTCHA.", "", "| Source | Present / normally loaded | Mean matched-term fraction | Visits adding terms beyond network | Visits adding terms beyond DOM |", "|---|---:|---:|---:|---:|"]
for key in keys:
    beyond = lambda base: sum(bool(set(r['sources'][key]['coverage']['matched_terms']) - set(r['sources'][base]['coverage']['matched_terms'])) for r in loaded)
    lines.append(f"| {key} | {rate(loaded,key)} | {100*mean_coverage(loaded,key):.1f}% | {beyond('network')} | {beyond('dom')} |")
lines += ["", "## Compiler priorities", "", "The current compiler reads recorded JSON and `html-lift` documents/XHR/fetches (`recording.rs`, `template::response_value`, `ssr::lift_html`), infers schemas/row shapes, and gates generated GET/GraphQL-query replay. HTML lift already extracts title/headings/links/tables/text blocks and suppresses scripts. The DOM sample here is rendered visible text, so it is only an approximate baseline for that existing static HTML lift. Source presence does not establish replay safety, endpoint parameter semantics, or answer correctness.", "", "Ranked additions and provisional relative weights follow below. Weights are engineering priors on candidate answer-bearing evidence, not calibrated probabilities, and never override provenance or existing replay guards."]
def evidence(key):
    extra = sum(bool(set(r['sources'][key]['coverage']['matched_terms']) - set(r['sources']['dom']['coverage']['matched_terms'])) for r in loaded)
    return f"OMW {rate(suites['omw-easy'],key)}, Tasks {rate(suites['tasks'],key)}; mean term coverage {100*mean_coverage(suites['omw-easy'],key):.1f}% / {100*mean_coverage(suites['tasks'],key):.1f}%; adds terms beyond rendered DOM on {extra}/{len(loaded)} normally loaded visits"

RECOMMENDATIONS = [
    f"1. **Hydration payloads first; initial content weight 1.0 when parsed and tied to the page entity.** {evidence('hydration')}. They contain typed, page-local records that the current HTML lift deliberately skips. Start with JSON script/global payloads, then framework-specific streaming decoders; do not treat arbitrary bootstrap program text as a parsed data record. Hidden payload fields are a concrete incremental signal, although lexical matches do not prove answers.",
    f"2. **JSON-LD, then microdata/RDFa; weight 0.9 for an entity matching the task.** JSON-LD: {evidence('json_ld')}. Microdata/RDFa: {evidence('microdata_rdfa')}. These are cheap, explicit schemas with compact entities. The latter is sparse and concentrated in the toy book/quote tasks, so ship the JSON-LD extractor first. Preserve entity type, scope and relation to the current page; organization/website boilerplate deserves less weight than a matching Product/Recipe/Event/Article.",
    f"3. **Form structure; weight 0.5 as navigation/parameter evidence, zero as evidence of a submitted result.** {evidence('forms')}. Field names/types and methods can expose search/filter parameters without interpreting bundles, especially in the local suite. Retain read/write method and action provenance; discovery of a form does not authorize submission, establish final state, or prove the resulting endpoint replayable.",
    f"4. **Meta/OpenGraph as a cheap supplement; weight 0.25, raise only for a precise matching title/entity.** {evidence('meta')}. Reach is broad and extraction cost tiny, but repeated brand/SEO/social descriptions produce easy false positives. Use it to identify the page and propose candidates, then confirm against primary payload/visible content; its reach alone should not outrank data records.",
    f"5. **Sitemaps and robots as bounded route discovery; answer weight 0, discovery priority 0.5 for sitemaps and 0.1 for robots.** Sitemaps: {evidence('sitemap')}. Robots: {evidence('robots')}. They expose vocabulary/routes beyond the start page; sitemap indexes are often maps of other maps. Do not compile URL strings or robots directives as answer rows. Expand selected task-related URLs in a later measurement to test whether route discovery actually improves task success.",
    f"6. **Published API specs/plugin manifests and feed discovery: opportunistic rather than universal probing; answer weight 0, discovery priority 0.3.** API artifacts: {evidence('api_specs')}. Feeds: {evidence('feeds')}. Distinguish a plugin descriptor from a fetched schema and a feed URL from fetched entries. Resolve advertised schemas/feeds only within a separately bounded, provenance-preserving follow-up. Spec existence does not establish anonymous access, auth availability, or replay safety. Security.txt/assetlinks are controls, not task APIs.",
    f"7. **JS bundle hints last; answer weight 0, discovery priority 0.05.** {evidence('js_hints')}. Expensive bundle reads and heuristic literal matches can find endpoints, but this run's samples add little task vocabulary. Do not synthesize requests from a string match; require an observed call or a validated published contract first.",
    "**Preserve the current JSON/HTML path as the baseline.** A successful observed, relevant JSON response keeps weight 1.0; HTML/visible content stays high (0.85), rather than being displaced by indirect artifacts. AX names can supplement visible text when available, but the serialized AX byte count includes large protocol overhead. Weights need later calibration against ground-truth answer extraction and measured task completion; this census cannot supply calibrated ranking probabilities.",
]
for line in RECOMMENDATIONS:
    lines += ["", line]

network_items = [i for r in rows for i in r['sources']['network']['items']]
row_arrays = [a for i in network_items for a in i.get('row_arrays', [])]
rejected = [i for r in rows for i in r['sources']['network'].get('rejected_items', [])]
framed_visits = [r for r in rows if any(i['body_sample'].startswith(")]}'") for i in r['sources']['network'].get('rejected_items', []))]
hydrate_kinds = collections.Counter(i.get('kind','unknown') for r in rows for i in r['sources']['hydration']['items'])
form_methods = collections.Counter(i['method'] for r in rows for i in r['sources']['forms']['items'])
bundle_items = [i for r in rows for i in r['sources']['js_hints']['items']]
map_items = [i for r in rows for i in r['sources']['sitemap']['items']]
api_items = [i for r in rows for i in r['sources']['api_specs']['items']]
schema_count = sum('"openapi"' in i.get('sample','') and 'schema_version' not in i.get('sample','') or '"swagger"' in i.get('sample','') or i.get('introspection',False) for i in api_items)
plugin_count = sum('schema_version' in i.get('sample','') for i in api_items)
gql_attempts = []
for r in rows:
    for err in r['sources']['api_specs']['errors']:
        try:
            item = json.loads(err)
        except ValueError:
            continue
        if 'graphql' in item.get('url','').lower():
            gql_attempts.append(item)
semantic = [i['semantic_bytes'] for r in rows for i in r['sources']['accessibility']['items']]
lines += ["", "## Supporting measurements", "",
    f"- Network: {sum(r['sources']['network'].get('observed_count',0) for r in rows):,} JSON-MIME/GraphQL candidates observed; {len(network_items):,} complete parseable JSON bodies retained, containing {len(row_arrays):,} root/immediate-child arrays ({sum(a['rows'] for a in row_arrays):,} elements; nested arrays are not counted). {len(rejected)} rejected-body diagnostics across {sum(bool(r['sources']['network'].get('rejected_items')) for r in rows)} visits retain the first 2 KiB, size and parser error. Rejected bodies do not enter network answer coverage.",
    f"- **Existing-source decoder gap:** {len(framed_visits)} OMW visits on {len({urlsplit(r['start_url']).hostname for r in framed_visits})} hosts returned bodies beginning with the XSSI prefix `)]}}'`. Google Finance samples additionally show decimal length frames and nested `wrb.fr` payload strings. These are not absent network data; ordinary JSON parsing rejects them. A follow-up framed-JSON decoder measurement should precede speculative bundle endpoint execution. This run did not decode them or validate any answer from them.",
    f"- Hydration item kinds: {dict(sorted(hydrate_kinds.items()))}. Counts are serialized artifacts and can duplicate one logical payload. Some inline JSON is configuration, not task data. Framework flags/markers prove detection, not full decoding.",
    f"- Sitemap bodies: {len(map_items)} valid bounded XML documents, {sum(i.get('url_count',0) for i in map_items):,} `<url>` entries and {sum(i.get('sitemap_count',0) for i in map_items):,} child-sitemap references. Counts include duplicate observations across tasks and are lower bounds for truncated/indexed/compressed maps.",
    f"- API artifact breakdown: **{schema_count} fetched schemas/introspection results; {plugin_count} plugin-manifest observations** across {len({r['start_url'] for r in rows if r['sources']['api_specs']['present']})} start URLs (Thumbtack, CoinMarketCap, Coursera). The `api_specs` table includes manifest discovery; these are pointers to YAML specs, which were not fetched. No result demonstrates usable schema coverage. Generic well-known reach largely reflects security.txt/assetlinks.",
    f"- GraphQL introspection: {len(gql_attempts)} failed GET-query attempts: " + "; ".join(f"`{i['url']}` → {i.get('status', i.get('error','unknown'))}" for i in gql_attempts) + ". GET-only probing cannot conclude that POST introspection is unavailable; the 405 endpoint specifically needs a query-only POST follow-up. No mutations were issued.",
    f"- Forms: {sum(form_methods.values())} form observations ({dict(sorted(form_methods.items()))}); the 30-task suite repeats toy form pages, so task-weighted reach overstates general-site reach.",
    f"- Bundles: {len(bundle_items)} successfully refetched/scanned bodies, {sum(i['bytes'] for i in bundle_items):,} scanned bytes, {sum(i['hint_count'] for i in bundle_items):,} matching quoted literals; category totals `/api/`={sum(i['api_literals'] for i in bundle_items)}, `graphql`={sum(i['graphql_literals'] for i in bundle_items)}, `.json?`={sum(i['json_query_literals'] for i in bundle_items)} (categories may overlap). Bundles with zero hints still contribute scan bytes but do not make `js_hints` present.",
    f"- AX semantic text median: {statistics.median(semantic):,.0f} bytes across {len(semantic)} successful snapshots. Compare this with the much larger serialized AX medians above before budgeting model context; the raw AX/DOM byte ratio mostly measures serialization overhead, not information gain.",
]

lines += ["", "## Collection bounds and caveats", "", "- Main-frame CDP session plus same-process frames; out-of-process iframe/worker traffic is not auto-attached. Fetch/XHR JSON MIME and observed GraphQL URLs count as network candidates. Up to 64 complete bodies ≤1 MiB are decoded per visit; non-JSON, base64, missing, oversized, or still-pending bodies are explicit partial results. No response headers, cookies, POST bodies, or form values are saved.", "- Navigation command gets 6 seconds; observation stops after at least 3 seconds and 900 ms without a relevant request start, or 9 seconds total, then `Page.stopLoading`. This is a bounded loading window, not proof of network idle or full hydration. DOM and AX snapshots each get 2 seconds. Combined work gets 19 seconds plus up to 900 ms context cleanup; cancellations and unavailable sources remain explicit.", "- Hydration checks named globals (`__NEXT_DATA__`, `__NUXT__`, `__INITIAL_STATE__`, `__APOLLO_STATE__`, `__RELAY`/store, Remix/React Router contexts, SvelteKit-prefixed globals), inline application/json, framework bootstrap markers including Next flight, and Astro island props. This does not execute embedded code or decode every framework's streamed/encoded wire format. Serialized globals and inline representations can duplicate the same logical data. Page code could already have deleted state.", "- JSON-LD is sampled verbatim with a JSON-validity flag; microdata/RDFa uses typed scopes and descendant properties plus standalone RDFa properties, capped at 100 properties/scope. It is a shallow census, not a standards-complete semantic parser. Meta includes named/property metadata, not just OpenGraph. Forms include method/action and field names/types/labels, never entered values.", "- Independent anonymous host GET probes use the task's original origin (redirects up to three hops), a census User-Agent, four-second timeout, and 1 MiB streaming body cap. These can differ from Chrome in cookies, TLS fingerprint, compression handling, bot gating, and redirect behavior. Robots and sitemap content is not used as a grant to crawl anything else. `/sitemap.xml` plus up to two sorted `Sitemap:` URLs from robots are fetched, no recursive sitemap-index expansion; URL versus child-sitemap counts are separate. Counts from truncated XML are lower bounds. Compressed sitemap bodies are not decompressed by this build.", "- API probes: `/openapi.json`, `/swagger.json`, `/.well-known/openapi.json`, `/.well-known/ai-plugin.json`; also `/.well-known/security.txt` and `/.well-known/assetlinks.json` as discovery controls, and up to four observed well-known links. A directory wildcard cannot be enumerated; other well-known resources remain untested. API presence requires an OpenAPI/Swagger/plugin JSON marker or a successful schema-introspection result; security/assetlinks content belongs to `well_known`, not API specs. HTML fallbacks are rejected. Up to six sorted observed GraphQL/extra well-known targets get bounded GET **query-only** introspection (`__schema` type/field names). Missing or disabled introspection does not mean no API exists. GraphQL endpoints without `graphql` in their path can be missed.", "- Feeds are advertised RSS/Atom link tags and samples of their URL/title/type; feed bodies are not fetched. JS URLs come from observed Script requests plus live script tags. The largest three are ranked by observed decoded `Network.dataReceived` bytes (zero/missing estimates sort by URL), anonymously refetched, and scanned over at most 1 MiB each. Case-sensitive quote-delimited string heuristics search `/api/`, `graphql`, and `.json?` with ≤240 surrounding characters on either side; counts can include non-endpoints and miss templates, computed/escaped/minified/split strings. Largest-by-observed-size can differ from largest true bundle. This is discovery evidence, not an API invocation contract.", "- Homepage coverage is not task completion: many tasks require navigating, filtering, logging in, or mutating form state. A query term appearing in menus, consent copy, metadata, a sitemap URL, or a telemetry response is a false positive for answer availability. Dynamic counts and dates are not validated. Repeated URLs and the toy form-heavy local suite skew task-weighted rates. Anti-bot/location/network conditions and fixed-time/sample caps lower detection. No conclusion of absence applies beyond this run, origin, and probe set."]
lines += ["", "## Failures, incomplete collection, and raw evidence", "", "| Suite | ID | Start URL | Load outcome | Cause/evidence |", "|---|---|---|---|---|"]
for r in rows:
    if r['load_status']=='loaded':
        continue
    cause = r.get('load_failure_reason') or r.get('snapshot_error') or r.get('navigation',{}).get('errorText') or r.get('navigation_error') or r.get('error') or (f"HTTP {r.get('http_status')}; title: {r.get('title','')}" if r.get('http_status') else r.get('title','No document status'))
    lines.append(f"| {r['suite']} | {r['id']} | {r['start_url']} | {r['load_status']} | {str(cause).replace('|','/').replace(chr(10),' ')[:400]} |")
lines += ["", "Per-source completeness (partial includes any bounded probe failure, even when some content was found):", "", "| Source | Measured | Partial | Unmeasured | Sample at 64 KiB cap |", "|---|---:|---:|---:|---:|"]
for key in keys:
    counts = collections.Counter(r['sources'][key]['status'] for r in rows)
    caps = sum(len(r['sources'][key]['sample'].encode())>=65533 for r in rows)
    lines.append(f"| {key} | {counts['measured']} | {counts['partial']} | {counts['unmeasured']} | {caps} |")
lines += ["", f"Elapsed maximum: {max(r['elapsed_ms'] for r in rows):,} ms. Lost CDP events: {sum(r.get('network_events_lost',0) for r in rows)}. Context-cleanup failures: {sum(bool(r.get('cleanup_error')) for r in rows)}. Work-deadline errors: {sum('deadline' in r.get('error','') for r in rows)}.", "", "Raw files: `sites.jsonl` (one row/task visit, all source samples, sizes, task terms, per-source matches, HTTP/probe errors, network arrays, scripts, forms), `run.json` (browser/version/limits/base revision), `summary.json` (recomputed aggregates). No provider keys or authenticated profile were used. Public content may still contain site-generated identifiers; snapshots are measurements, not vetted datasets.", "", "## Reproduce", "", "From the census worktree:", "", "```sh", "mkdir -p .local/data .local/state .local/run", 'export XDG_DATA_HOME="$PWD/.local/data" XDG_STATE_HOME="$PWD/.local/state" XDG_RUNTIME_DIR="$PWD/.local/run"', 'export WEBJIT_CHROMIUM="$(command -v chromium)" WEBJIT_JIT=0', "cargo build --release", "cargo build --release -p webjit-jit --example census", "target/release/webjit browser start --headless", "# Set WEBJIT_CDP to the explicit loopback endpoint printed by browser status.", "# The tool refuses 19222 and browsers containing existing nonblank pages.", "export WEBJIT_CDP=http://127.0.0.1:PORT", "target/release/examples/census", "target/release/webjit browser stop", "uv run bench/census-report.py", "```", "", "Optional `CENSUS_LIMIT=4` and an output-directory argument run a pilot; they are not used for the final 113-row dataset. The report generator is offline and rejects missing/duplicate tasks, over-budget visits, oversized samples, or unconfirmed context cleanup. Stop the owned browser even if a run fails.", "", "## Validation", "",
    "- `cargo build --release` — passed; product source/manifests/lockfile unchanged.",
    "- `cargo build --release -p webjit-jit --example census` — passed.",
    "- `cargo test --workspace --release` — 197 passed, 0 failed, 78 ignored (live/provider-dependent tests remain opt-in).",
    "- `cargo test --release -p webjit-jit --example census` — 3 passed: URL/instruction removal and exact-token matching; root/immediate array and sitemap counts; task-independent UTF-8 sample bounds.",
    "- `cargo clippy --workspace --all-targets -- -D warnings` — passed. Cargo still emits the existing manifest warning that `webjit` and `wj` share `cli/src/main.rs`.",
    "- `cargo fmt --all --check`; `git diff --check` — passed.",
    "- `WEBJIT_JIT=0 WEBJIT_CDP=http://127.0.0.1:35817 target/release/examples/census` — 113 rows, no work deadlines, no event loss, all context disposals confirmed. Final dataset uses the diagnostic-complete run; an earlier pilot/run under `.local/` is excluded.",
    "- `uv run bench/census-report.py` — passed dataset invariants and rebuilt both report and summary offline.",
    "- With isolated XDG paths, `target/release/webjit browser stop` and `target/release/webjit browser status` both confirmed `owned browser stopped`. Daily browser port 19222 was never accessed.",
    "", "Remaining measurement limits are above; no product changes, pushes, merges or PRs were made."]
(OUT / "REPORT.md").write_text("\n".join(lines)+"\n")
print(json.dumps(summary, indent=2))
