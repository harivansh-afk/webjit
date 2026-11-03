| Mode | Eligible | Judge A | Judge B | B verified=true | B verified=false | B unassessed | Median wall | Median calls | Capped |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| off r1 | 72 | 42/72 (58.3%) | 40/72 (55.6%) | — | — | 40/72 (55.6%) | 26.95s | 5 | 11 |
| off r2 | 71 | 33/71 (46.5%) | 42/71 (59.2%) | — | — | 42/71 (59.2%) | 30.06s | 6 | 8 |
| gate r1 | 72 | 33/72 (45.8%) | 36/72 (50.0%) | 36/46 (78.3%) | — | 0/26 (0.0%) | 40.13s | 8 | 27 |
| grade r1 | 72 | 34/72 (47.2%) | 41/72 (56.9%) | 29/40 (72.5%) | 12/23 (52.2%) | 0/9 (0.0%) | 35.97s | 7 | 12 |

Pass, trust splits, timing and capped counts above use each repeat's eligible tasks. All 83 tasks were attempted per repeat; errors remain failures. Off/gate files are historical, not concurrent controls. Legacy gate true is inferred only for completed returns with accepting final verdicts; uncompleted rejected candidates are unassessed.

| Mode | All-task median wall | Median calls | Capped | Run errors | Judge errors |
| --- | ---: | ---: | ---: | ---: | ---: |
| off r1 | 26.36s | 5 | 13 | 1 | 2 |
| off r2 | 30.06s | 6 | 9 | 1 | 4 |
| gate r1 | 48.66s | 9 | 35 | 1 | 0 |
| grade r1 | 38.88s | 8 | 18 | 1 | 2 |

Wall ceiling: 30.996s. Gate: FAIL.
- judge_b_at_least_56_percent: PASS
- wall_within_15_percent_of_both_off_repeats: FAIL
- verified_precision_at_least_70_percent: PASS
