| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 14 | 8/14 | 6/14 | 27.14s | 69 | 0 | 1,316,842 | 0 | 0 / 0 | 13/14 |
| 1 / on | 14 | 7/13 | 6/13 | 27.42s | 75 | 39 | 1,728,939 | 46,496 | 0 / 39 | 13/14 |
| 2 / off | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |
| 2 / on | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |

Default gate: OFF (gate not met or incomplete)

- off-r1: 1 execution errors; 1 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load 16.86.
- on-r1: 1 execution errors; 1 rows missing usage; 1 rows not judged; 2 judge cells not graded; median load 13.89.
- off-r2: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load None.
- on-r2: 0 execution errors; 0 rows missing usage; 0 rows not judged; 0 judge cells not graded; median load None.

| Deopt | Off r1 | On r1 | Off r2 | On r2 |
|---|---:|---:|---:|---:|
| AssertionError | 4 | 5 | 0 | 0 |
| EOF without return | 38 | 44 | 0 | 0 |
| Guard failure | 1 | 0 | 0 | 0 |
| LookupError | 8 | 6 | 0 | 0 |
| RuntimeError | 6 | 7 | 0 | 0 |
| Target missing | 0 | 1 | 0 | 0 |
