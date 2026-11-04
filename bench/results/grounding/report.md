| Set / arm | Smoke pass | Judge A | Judge B | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| smoke before | 24/30 (80.0%) | — | — | 5.46s | 1 / 48 | 5667.5 / 258958 | 30/30 |
| smoke after | 26/30 (86.7%) | — | — | 4.94s | 1 / 59 | 5520.5 / 425697 | 30/30 |
| gate before | — | 9/20 (45.0%) | 9/20 (45.0%) | 35.84s | 7 / 145 | 81501 / 1961347 | 19/20 |
| gate after | — | 13/20 (65.0%) | 13/20 (65.0%) | 24.60s | 6 / 132 | 82399 / 1904271 | 19/20 |

| Mode / repeat | Judge A | Judge B | True-label precision | True-label recall | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| off r1 | — | — | — | — | — | — | — | 0/0 |
| grade r1 | — | — | — | — | — | — | — | 0/0 |
| off r2 | — | — | — | — | — | — | — | 0/0 |
| grade r2 | — | — | — | — | — | — | — | 0/0 |

Default decision: OFF (measurements incomplete).

Failures (retained; missing usage is not counted as zero):
- gate-after.judged.jsonl: 1 execution errors, 0 judge errors.
- gate-before.judged.jsonl: 1 execution errors, 1 judge errors.
