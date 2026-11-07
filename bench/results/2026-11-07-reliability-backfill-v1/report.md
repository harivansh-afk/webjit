Source: bench/results/2026-11-07-reliability-backfill-v1.jsonl
Model: sonnet; repeats: 1; parallel: 1; mode: backfill.
Preparation: emulated: webjit look <root> (backfill command unavailable). Preparation time is excluded; no task was run before measurement.

| Task | webjit pass | Tokens | Wall s | agent-browser pass | Tokens | Wall s | Token ratio | Wall ratio |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| wiki-search | 0/1 | — | 600.7 | 1/1 | 36,545 | 21.0 | — | 28.57 |
| pypi-history | 1/1 | 13,740 | 15.4 | 1/1 | 34,936 | 14.3 | 0.39 | 1.08 |
| mdn-methods | 1/1 | 22,627 | 365.5 | 1/1 | 20,944 | 10.0 | 1.08 | 36.56 |
| github-tag | 1/1 | 33,887 | 488.9 | 1/1 | 28,693 | 24.3 | 1.18 | 20.16 |
| hn-comment | 1/1 | 14,305 | 11.0 | 1/1 | 21,086 | 10.9 | 0.68 | 1.01 |
| docs-buffer | 1/1 | 12,580 | 8.1 | 1/1 | 28,548 | 15.8 | 0.44 | 0.51 |

webjit all-pass tasks 5/6; overall pass 5/6; agent-browser 6/6; wall ratio 12.67; token ratio 0.50 (webjit / agent-browser).
Gate: FAIL; missing runs: 0; execution errors: 1; backfill errors: 0; deopts: 8 (unavailable: 1).
Medians include failures; unavailable metrics omitted. p90 is nearest rank. Summary ratios divide pooled medians; missing repeats fail the gate.
