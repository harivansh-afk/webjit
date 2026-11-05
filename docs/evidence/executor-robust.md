# Executor robustness

Work in progress on `executor-robust`, based on main `f5e3344`.

Historical measurement counts one terminal DEOPT per executed program, using the
first line of host feedback rather than repeated text in subsequent briefs.
Executor errors include lookup, action, and guard failures; contract failures and
missing returns remain in total deopts only. Role mismatches require the same
label under a different role in the returned observation. Truncated observations
make that count a lower bound. Missing trace detail is never inferred.

Commands and paired measurements will be recorded here. Not ready to merge.
