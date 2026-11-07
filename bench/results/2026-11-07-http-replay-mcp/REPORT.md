# MCP task-fetch compilation and anonymous HTTPS

Base: `http-replay` fast-forwarded to main `5b828e37`. All Cargo commands use this worktree's own `target` directory. No push. Original probe2 transcripts and retained state were read only; all 614 retained files still match the pre-experiment copy.

## Behavior

- Program-issued JSON fetches carry task metadata into background ingest even if `done()` is unverified or execution deopts. MCP already invoked ingest after each `do`; the defect was acceptance-gated task metadata and compilation. Success output previously went to `/dev/null`, explaining empty ingest logs. Logs now include the queue entry and ingest report. The next MCP `look` joins pending ingest before loading the atlas.
- Task-fetch functions lead both the rendered brief and persisted `sdk_brief.md`; endpoint catalog order and existing function names remain stable.
- GETs to unvisited HTTPS origins run anonymously: no profile cookies, recorder credentials, cookie writes, or auth refresh. Evidence records `cookies: none`. Non-GET and explicitly credentialed requests retain the visited-origin restriction. Visited requests retain profile cookies.

## Verification

Commands, from `.worktrees/http-replay`:

```sh
export CARGO_TARGET_DIR=$PWD/target
cargo build --release
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
git diff --check
cargo test --release --test mcp mcp_unverified_fetch_compiles_before_the_next_look -- --ignored --nocapture
cargo test --release -p webjit-cdp unvisited_https_get
uv run bench/measure.py run --suite real --arms webjit --tasks discourse-newest --repeats 1 --label http-replay-mcp
```

The ignored MCP regression launches disposable stock Chromium and a loopback JSON fixture, then sends initialize → do → look over stdio JSON-RPC. The answer is deliberately unverified and no registry exists; the immediate look must offer `site.latest_topics(ascending: bool, order: str)` first and the ingest log must report success. No model or external HTTP is involved.

The loopback TLS regression failed before the change with `fetch refused URL or redirect ...; allowed origins: null; visit the target normally first`, then passed. It checks an anonymous GET plus redirect, absence of Cookie/Authorization, no CDP cookie access or writes, refusal of POST/HEAD/explicit credentials, and preservation of cookies after visiting. The program regression also checks `request.cookies == "none"` in recorded fetch evidence.

Final results: release build passed; workspace release tests **540 passed, 0 failed, 193 ignored**; clippy, fmt, and diff checks passed. The stdio MCP regression passed separately (7.31 s). The only Cargo diagnostic was the pre-existing manifest warning that the same source is used for the `webjit` and `wj` binaries.

## Real Claude harness

| Phase | Harness result | Total wall time | Tool calls |
| --- | --- | ---: | ---: |
| Cold | pass | 18.005 s | 1 |
| Warm | pass | 15.421 s | 2 |

Claude Opus 5.5; total reported model cost $0.1139968. These are full agent times, not HTTP replay timings. Cold called `do` with `navigate(...)` followed by `fetch('https://meta.discourse.org/latest.json?order=created&ascending=false')`. Both answers were unverified because of constructed topic URLs, and no automatic task replay occurred; grounding is the separate job identified in the request. Compilation nevertheless succeeded.

Warm `look` returned:

```text
sdk:
  site.latest_topics(ascending: bool, order: str) -> list[LatestTopicsRow]; rows {title:str | None,id:int | None,created_at:str | None,fancy_title:str | None,fancy_title_localized:bool | None,locale:None | str,...}; e.g. site.latest_topics(ascending=False, order='created')
  site.list_hot() -> list[ListHotRow]; rows {name:None | str,id:int | None,username:str | None,avatar_template:str | None,admin:bool | None,trust_level:int | None,...}; e.g. site.list_hot()
```

The model chose a raw fetch for its second call despite the offered function. All three `runs/*/ingest.log` files in `.local/bench/2026-11-07-http-replay-mcp/discourse-newest/1/webjit/data/webjit` are nonempty and contain `status: ok`; compile times were 0.1123, 0.1803, and 0.1167 s. The atlas contains generated `latest_topics` with `program_fetch: true` and the task metadata.

The harness froze its binary before the final persisted-brief ordering change finished building. Its rendered warm brief is correct, but its saved `sdk_brief.md` still starts with `list_hot`. Final-binary verification reuses the exact cold program through stdio MCP in fresh state, without another model call, and checks both forms of the brief. The harness artifacts are preserved unchanged.

Raw evidence: [cold transcript](discourse-newest-1-webjit-cold.json), [warm transcript](discourse-newest-1-webjit-warm.json), [results](../2026-11-07-http-replay-mcp.jsonl), [manifest](manifest.json). All browsers used isolated XDG state and owned disposable stock Chromium; port 19222 was never used.

Final release verification passed using the harness cold program through MCP in fresh `.local/mcp-followup/final-live` state:

```sh
uv run bench/results/2026-11-07-http-replay-mcp/verify_mcp.py
```

```text
sdk_brief first: latest_topics(ascending: bool, order: str) -> list[LatestTopicsRow]
binary SHA256: f1dfdbfb7675543aba4c9fe604ce60ebfcdd45cc58d308a0fe043312df709986
```

[Final do response](final-mcp-do.json), [final look response](final-mcp-look.json), and [persisted brief](final-sdk-brief.md) preserve the final-binary evidence. Both final-run ingest logs report success. No additional model call was made. No work remains for these two defects; automatic replay of these unverified answers remains subject to the separate grounding fix.
