# Registry reuse

`Registry::nearest(site, task, k)` accepts a host/URL (`&str`) or a `Site` with
an explicit atlas platform id and path. Host/URL lookup reads platform metadata
only through the public `webjit_program::sdk::Sdk` loader (also used by JIT);
it never fingerprints page content itself. Same-host entries rank before
same-platform entries on other hosts. Within that order: platform match, shared
case-folded tokens, path segment prefix, success rate, recency, then stable id.
Unrelated sites and ineligible/consistently failing entries are omitted. A linked
variant inherits its base's search terms and reliability on the same host.

```sh
webjit registry nearest --site books.test --task 'Read Foundation price' -k 2
webjit do --reuse ID --args '{"p1":"Foundation"}' --task 'Read Foundation price'
webjit do replacement.py --base ID --task 'Read Foundation price and author'
```

Inside a program, `answer = reuse("ID", p1="Foundation")` executes the stored
program on the current tab in a separate Python heap. Navigate to that host first.
It shares the executor's navigation policy, action/evidence state, and deadline;
the inner `done()` returns to the caller. The sub-program must pass fresh grounding.
The outer `done()` checks its own answer against the combined live evidence.
Nesting is bounded at eight calls. Slot values are strings; omitted slots retain
their example values, unknown slots fail. Binding rewrites only complete parsed
Python string literals, never source fragments or f-strings.

Explicit reuse replays with new slots, checks grounding and visible access walls,
and stores a new capability linked by `base` only on success. Cross-host reuse
requires a replacement program; a platform suggestion is a starting point for
editing. `base` always executes the entire replacement, discarding repair history.
Successful stores count the initial successful run as `ok=1`.

## Integration for the parallel brief/MCP owner

In `cli/src/ops.rs`, inside `Ops::look`, immediately after
`let brief = crate::brief::page(&s).await?;` on the ordinary non-replay path and
before `crate::jit::finish(&b.conn).await`, make `brief` mutable and append:

```rust,ignore
if let Some(task) = task {
    if let Some(section) = webjit_registry::brief_section(s.url().await?.as_str(), task) {
        brief.push('\n');
        brief.push_str(&section);
    }
}
```

`brief_section` is also a method on an opened `Registry` for isolated tests.
It returns at most two matches in less than 300 characters, or `None`.
Pass an explicit `Site` if the brief already has an atlas platform identity.

`mcp.rs` and `ops.rs` are deliberately untouched in this branch. To expose
`do(program=..., base=...)` and `do(reuse=..., args=...)` through MCP, add those
optional request fields and use
`program::request_source(program.unwrap_or_default(), &program::DoOptions { reuse, args, base })?`
before the existing `Ops::do_task` call. The CLI already takes this path.
This carries a JSON comment header through existing session/continuation handling;
`program::execute` consumes it before executing Python. No synthetic Python is
evaluated to dispatch a reuse request.

The only interpreter edits are one `"reuse"` entry in `FUNCTIONS` and a three-line
early dispatch in `Executor::python_host_inner` (`crates/program/src/python.rs`).
All sub-program behavior lives in `crates/program/src/reuse.rs`; executor state
and its default are each one new field, plus the module declaration/re-export.

## Registry storage

Tasks, programs and slot examples are sensitive local data. Registry roots/site directories
are created or repaired to 0700; capabilities, locks and quarantine files use 0600. Explicit
exports remain the export owner's responsibility. Symlinked store paths are rejected.
Site keys use the parsed host even when a task URL contains userinfo; credentials never
become a site-directory component. Task/program contents remain sensitive private data.

Each capability has independent `schema_version`, `evidence_version` and `contract_version`
fields. Missing, stale and unknown future versions cannot replay. Reads never upgrade old
proofs. A fresh successful program replaces known older entries; future versions require an
upgrade or moving the file aside. `status` reports current/stale/corrupt/future counts with
paths and repair guidance. `list_checked`, `find_checked`, `record_checked`, `clear_checked`
return errors; older wrappers keep their signatures and report diagnostics to stderr.

A bounded metadata generation cache (eight snapshots) indexes site/id and compiles each
entry's template once. Atomic rename/inode, size, nanosecond mtime/ctime and mode invalidate
the cache, including replacements by other processes. Reads accept at most 256 KiB per entry,
32 MiB of candidate input and 8192 paths per snapshot, across at most 256 site directories.
Excess stores require pruning or moving excess entries aside; missing files differ from
invalid or unreadable files. Directory enumeration/permission errors are never missing state.

Mutations acquire the root `.registry.lock`, then a site's stable `.lock`, with a five-second
bounded nonblocking wait. Locks are never unlinked. Root locking serializes global retention;
site locking protects capability transactions. Writes sync a unique private temporary file,
rename it, then sync the directory. Interrupted temporary files cannot replace committed JSON
and are removed during maintenance. Counters saturate and successful stores preserve failures.

Every store enforces these defaults; `gc(Limits)` also allows explicit maintenance:

| Scope | Entries | Bytes | Age |
| --- | ---: | ---: | ---: |
| Site capabilities | 64 | 4 MiB | 90 days |
| All capabilities | 256 | 16 MiB | 90 days |
| Global quarantine | 8 | 1 MiB | 7 days |

Oldest filesystem modification time is evicted first, then path breaks ties. The newly stored
entry is protected. Malformed/oversized entries move to private quarantine without rewriting
their bytes, then quarantine caps apply (a single oversized original may be evicted).
`prune` also removes stale evidence; future versions survive unless ordinary retention evicts
them. `clear_checked` removes JSON paths even when malformed and, for global clear, quarantine.
Deletion failures name the path and are errors. Counts exclude stable lock files/directories;
site directories remain to preserve lock identity, bounded to 256. Neither store nor maintenance
loads arbitrary files or follows a symlink outside the selected root.
