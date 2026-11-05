# webjit-program

Public API:

- `parse(&str) -> Result<webjit_core::Program, ParseError>` parses the Python
  prototype's line grammar, including permissive quoted/unquoted values, all
  target forms (`e42` becomes a numeric core ref), guards, reads, comments and
  multiline returns. Programs contain 1–60 statements, matching Python's model.
- `Executor::new(Arc<dyn Surface>)` creates a stateful executor;
  `with_tabs(Arc<dyn Tabs>, usize)` enables parallel read-only navigation groups.
- `Executor::run(&mut self, &Program, HashMap<String, String>) -> Outcome` executes
  actions and returns `Status::Done` or `Status::Deopt`, answer, step, reason,
  variables, brief, cumulative environment milliseconds, observations and
  parallel segment count.
- `parallel_groups(&[Stmt]) -> Vec<(usize, Vec<(usize, usize)>)>` detects independent
  segments using exclusive end indices, exactly as the prototype.

Batches resolve all targets before issuing any action. A click or submit-fill
ends a batch. Navigation and each completed action batch call `settle()` once;
a false settle result is nonfatal. Cached trees survive reads, guards and runs,
and are invalidated before navigation/actions. URL guards query `Surface::url()`.
Failures retain variables and obtain a 1500-token brief. A missing return also
deopts. Brief failure is included in the outcome instead of escaping it.

Parallel groups open and retain at most `max_parallel` surfaces, reuse those
surfaces across groups/runs, and use a semaphore. Subprograms start with empty
variables. All segments finish before results are checked in source order;
variables merge only if all succeed, with later segments overwriting duplicate
names. A group contributes its elapsed wall time, rather than summed segment
times. Tab opening is excluded, matching Python. Observations include failed
subprogram briefs and the main deopt brief. The supplied `Tabs` implementation
owns tab lifetime because the core trait has no close method.

Deliberate differences and contract choices:

- Core `resolve` is authoritative: a stale ref never falls back to role/name.
  Core node text/lines formatting and lookup error wording are retained.
- URL checks use live `Surface::url()` rather than the cached tree URL, as required.
  URL absence is ignored, matching Python. `*` crosses slashes and `**` behaves
  as `*`. The small matcher also supports `?`, character classes, and literal
  braces/backslashes/unclosed brackets with Python `fnmatch` semantics.
- `read all` stops at 500, as required, rather than Python's off-by-one 501.
- Regexes use Rust `regex`, with case-insensitive and dot-all matching. Python
  lookaround/backreferences are unsupported and deopt with `RegexError`.
  An unmatched optional first capture deopts because variables must be strings.
- Variables arrive as a Rust `HashMap` without insertion order. Return replacement
  uses sorted variable names for deterministic results; replacement values that
  contain other placeholders can therefore differ from Python's insertion order.
- A zero parallel limit becomes one instead of deadlocking. Surface errors map to
  `LookupError` or `RuntimeError`; parse/regex failures have typed reasons.
- Surface call timing includes failed calls; observation counts include successful
  tree/brief calls. Executor panics are programmer bugs, not surface errors.

No model loop, model calls, live browser automation or benchmark agents are part
of this crate. Tests use scripted surfaces/tabs and Tokio only.
