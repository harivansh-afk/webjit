| Set / arm | Smoke pass | Judge A | Judge B | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| smoke before | 24/30 (80.0%) | — | — | 5.14s | 1 / 49 | 5527 / 286804 | 29/30 |
| smoke after | 28/30 (93.3%) | — | — | 5.90s | 2 / 63 | 12371 / 419994 | 30/30 |
| gate before | — | 10/20 (50.0%) | 11/20 (55.0%) | 18.46s | 6 / 128 | 77928.5 / 1819426 | 20/20 |
| gate after | — | 13/20 (65.0%) | 15/20 (75.0%) | 22.03s | 5.5 / 125 | 66073 / 1599031 | 20/20 |

| Mode / repeat | Judge A | Judge B | True-label precision | True-label recall | Median wall | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| off r1 | 40/83 (48.2%) | 45/83 (54.2%) | — | — | 21.68s | 5 / 508 | 63234 / 7774856 | 83/83 |
| grade r1 | 45/83 (54.2%) | 41/83 (49.4%) | 35/51 (68.6%) | 35/41 (85.4%) | 28.77s | 6 / 549 | 72394 / 8580932 | 82/83 |
| off r2 | 40/83 (48.2%) | 44/83 (53.0%) | — | — | 21.91s | 5 / 511 | 63674 / 8137593 | 83/83 |
| grade r2 | 41/83 (49.4%) | 46/83 (55.4%) | 39/53 (73.6%) | 39/46 (84.8%) | 27.62s | 6 / 550 | 68763 / 8885789 | 83/83 |

Default decision: OFF.

Calls and tokens above are planner usage; Decisions token usage is not exported.

| Mode / repeat | True / false / unassessed | Verifier checks | Capped | Median start load |
|---|---:|---:|---:|---:|
| off r1 | 0 / 0 / 83 | 0 | 11 | 3.41 |
| grade r1 | 51 / 22 / 10 | 100 | 16 | 3.52 |
| off r2 | 0 / 0 / 83 | 0 | 10 | 2.13 |
| grade r2 | 53 / 16 / 14 | 97 | 15 | 2.17 |

Failures (retained; missing usage is not counted as zero):
- easy-grade.judged.jsonl: 1 execution errors, 4 judge errors, 1 cleanup errors.
- easy-off.judged.jsonl: 0 execution errors, 6 judge errors, 0 cleanup errors.
- gate-after.judged.jsonl: 0 execution errors, 0 judge errors, 0 cleanup errors.
- gate-before.judged.jsonl: 0 execution errors, 0 judge errors, 0 cleanup errors.
