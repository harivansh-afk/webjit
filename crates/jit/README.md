# Compiler metadata and retention

The compiler runs locally and does not call a model. `endpoints.json` is the
SDK metadata ABI; Python files are derived exports. `format.json` is its detached
version envelope: `{"format_version":1,"sdk_abi":1,"metadata":"endpoints.json"}`.
Keeping the payload as an array preserves existing SDK and graph readers. Shared
platform records also carry `format_version` and `sdk_abi`. `platform.json` keeps
its origin-keyed identity map and adds `format_version: 1`. Legacy endpoint arrays
and `{endpoints, origins}` wrappers migrate after full validation, preserving
origin grants and function/argument identities. Unsupported versions, invalid
shapes and oversized files are errors; the compiler does not reset those files.
Move the original catalog aside explicitly to rebuild it. Copies exported with
`jit compile --out` include the envelope.

The runtime loader in `crates/program/src/sdk.rs` still has its historical
Python-artifact presence gate and legacy Monty filename. Removing that gate and
making that reader reject unknown versions belongs to its owner (slice 4).
Compiler version validation does not imply runtime version validation. The Monty
export uses an explicit support source, tested against the existing goldens;
it no longer slices and rewrites the CPython implementation at runtime.

## Sensitive data

Raw recordings can contain private page content, credentials, full request URLs,
request bodies and responses. Retry copies use private directories (0700) and
atomic files (0600). Successful ingest/import removes compiler retry copies;
user-supplied input recordings are never deleted by the library. The detached
CLI's explicit `--remove-recording` additionally deletes its successful run input.
Failed inputs remain available within the retention budgets below.

Published metadata, Python exports and briefs redact credential-shaped fields
(passwords, secrets, tokens, API keys, authorization, cookies, session IDs,
CSRF/XSRF), recognizable bearer/basic/key/JWT values, URL userinfo and fragments,
sensitive URL query/path values, and JSON/form request-body fields. Recorded
JavaScript action targets are omitted because they can contain literal secrets;
values explicitly named as credential fields are redacted too. Schema types
remain intact; legacy schema value annotations are removed. Header credentials
retain CDP's hashed representation. Shared platform parameter examples omit user
values; only fixed protocol selectors are retained. This policy is not general
PII removal: arbitrary private page text and unrecognized secret formats may
remain in host-local examples. Do not publish a personal atlas as public data
without reviewing it.

## Budgets

- One input JSONL: 16 MiB and 4,096 records; reads are bounded before allocation.
  A compile/retry batch is limited to 4,096 records and 32 MiB serialized input.
- Retry history, including imports: at most 20 files, 32 MiB, and 30 days.
  Rotation runs before loading history and on success/failure. Success clears it.
- Host and platform catalogs: at most 512 entries, 512 KiB per entry, 8 MiB total
  serialized metadata. Platform identity maps retain 20 origins and at most
  512 KiB. Host eviction uses a bounded separate LRU so retained
  function/argument identities and catalog order stay stable. Shared merges move
  refreshed entries to the tail. Disabled markers for obsolete endpoint variants
  expire after 30 days; a current drifted endpoint never re-enables through age.
  Marker directories are limited to 1,024 files and 8 MiB; a busy current set
  fails closed with inspection guidance. New row-path variants replace obsolete
  variants of the same shared request contract while retaining callable names.
- Compiler-owned host data: 128 hosts and 256 MiB per atlas namespace, with a
  64 MiB reservation per active host. `.platforms` has the same separate budget.
  GC takes the root rotation lock and skips hosts with active compile locks.
  Busy budgets reject new work. Graph/source files and stable host locks survive
  JIT eviction. Direct low-level `compile_host` enforces the per-host catalog cap;
  callers hold its host lock (including graph seed). Atlas-wide GC runs at the ingest/import/inline/explore/observe entry points.
- CLI runs: 20 directories, 256 MiB and 30 days, reserving 64 MiB per active run.
  Creation is serialized. Per-run locks protect writers and detached ingestion;
  a five-minute pending lease protects the handoff. Active runs are never evicted.
  The recording writer lives in `cli/src/session.rs`; its independent upstream
  network/body bounds still apply while a recording is being written.
- Compiler logs: at most 20 lines of at most 4 KiB each.

Host locks precede platform locks. GC only tries host locks; it never waits while
holding the rotation lock. Lock files are not removed when compiler host data is
evicted. Private IO helpers are local to this crate because the shared core API
and dependency changes are outside this slice's ownership.
