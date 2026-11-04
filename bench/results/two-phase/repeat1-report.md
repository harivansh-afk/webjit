| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall | Planner calls | Completion calls | Planner tokens | Completion tokens | Accepted / fallback | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 83 | 36/83 | 41/83 | 30.01s | 528 | 0 | 8,198,858 | 0 | 0 / 0 | 82/83 |
| 1 / on | 83 | 29/83 | 36/83 | 27.73s | 431 | 209 | 7,674,218 | 294,905 | 31 / 178 | 81/83 |
| 2 / off | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |
| 2 / on | 0 | 0/0 | 0/0 | — | 0 | 0 | 0 | 0 | 0 / 0 | 0/0 |

on-r1: completion acceptance 31/209 (14.8%); 178 fallbacks, including 163 explicit abstentions; 379477 ms recorded completion wall; 0 calls without provider usage.

Default gate: OFF (gate not met or incomplete)

- off-r1: 1 execution errors; 1 rows missing usage; 0 rows missing wall; 0 rows not judged; 1 judge cells not graded; median load 2.12.
- on-r1: 2 execution errors; 2 rows missing usage; 1 rows missing wall; 0 rows not judged; 2 judge cells not graded; median load 2.245.
- off-r2: 0 execution errors; 0 rows missing usage; 0 rows missing wall; 0 rows not judged; 0 judge cells not graded; median load None.
- on-r2: 0 execution errors; 0 rows missing usage; 0 rows missing wall; 0 rows not judged; 0 judge cells not graded; median load None.

| Deopt | Off r1 | On r1 | Off r2 | On r2 |
|---|---:|---:|---:|---:|
| AssertionError | 49 | 34 | 0 | 0 |
| Blocked return | 1 | 2 | 0 | 0 |
| EOF without return | 269 | 203 | 0 | 0 |
| Guard failure | 6 | 0 | 0 | 0 |
| LookupError | 41 | 54 | 0 | 0 |
| Parse error | 0 | 1 | 0 | 0 |
| RuntimeError | 57 | 51 | 0 | 0 |
| Target missing | 7 | 2 | 0 | 0 |
| click had no effect on button "Mac menu" | 0 | 1 | 0 | 0 |
| click had no effect on link "Learning and Perception" | 1 | 1 | 0 | 0 |
| landed on an error page (Access Denied); go back and use the site's own navigation | 3 | 2 | 0 | 0 |
| landed on an error page (Department of Justice / Homepage / United States Department of Justice); go | 1 | 1 | 0 | 0 |
| landed on an error page (Just a moment...); go back and use the site's own navigation | 1 | 1 | 0 | 0 |
| landed on an error page (seatgeek.com); go back and use the site's own navigation | 4 | 0 | 0 | 0 |
| missing run_program | 18 | 7 | 0 | 0 |
| navigate to https | 3 | 2 | 0 | 0 |
