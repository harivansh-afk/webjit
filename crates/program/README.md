# webjit-program

Public API:

- `Executor::new(Arc<dyn Surface>)` creates a stateful executor;
  `with_tabs(Arc<dyn Tabs>, usize)` enables parallel read-only navigation groups.
- `Executor::run_python(&mut self, &str) -> Outcome` executes
  actions and returns `Status::Done` or `Status::Deopt`, answer, step, reason,
  variables, brief, cumulative environment milliseconds, observations and
  parallel segment count.

Deliberate differences and contract choices:

- Core `resolve` is authoritative: a stale ref never falls back to role/name.
  Core node text/lines formatting and lookup error wording are retained.
- URL checks use live `Surface::url()` rather than the cached tree URL, as required.
  URL absence is ignored, matching Python. `*` crosses slashes and `**` behaves
  as `*`. The small matcher also supports `?`, character classes, and literal
  braces/backslashes/unclosed brackets with Python `fnmatch` semantics.
- `read_all` stops at 500, as required, rather than Python's off-by-one 501.
- Regexes use Rust `regex`, with case-insensitive and dot-all matching. Python
  lookaround/backreferences are unsupported and deopt with `RegexError`.
  An unmatched optional first capture deopts because variables must be strings.
- A zero parallel limit becomes one instead of deadlocking. Surface errors map to
  `LookupError` or `RuntimeError`; Python/regex failures have typed reasons.
- Surface call timing includes failed calls; observation counts include successful
  tree/brief calls. Executor panics are programmer bugs, not surface errors.

No model loop, model calls, live browser automation or benchmark agents are part
of this crate. Tests use scripted surfaces/tabs.
