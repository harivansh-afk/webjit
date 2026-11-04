| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 3 | 0/3 | 1/3 | 19.13s | 17 | 0 | 208,974 | 0 | 0 / 0 | 3/3 |
| 1 / on | 3 | 1/3 | 1/3 | 21.19s | 17 | 10 | 311,145 | 0 | 0 / 10 | 3/3 |
| 2 / off | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |
| 2 / on | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |

Default gate: OFF (gate not met or incomplete)

- off-r1: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load 11.57.
- on-r1: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load 8.67.
- off-r2: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load None.
- on-r2: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load None.

| Deopt | Off r1 | On r1 | Off r2 | On r2 |
|---|---:|---:|---:|---:|
| AssertionError | 0 | 1 | 0 | 0 |
| EOF without return | 7 | 10 | 0 | 0 |
| Guard failure | 1 | 0 | 0 | 0 |
| LookupError | 1 | 0 | 0 | 0 |
| RuntimeError | 4 | 4 | 0 | 0 |
| missing run_program | 2 | 0 | 0 | 0 |
