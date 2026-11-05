| Repeat / arm | N | Judge A | Judge B | Median wall s | Mean calls | Total tokens | Empty cap hits | Empty answers | Crashes | B on prior caps |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 / off | 83 | 41 | 39 | 31.62 | 6.60 | 7,791,486 | 10 | 11 | 0 | 4/19 |
| 1 / on | 83 | 22 | 28 | 17.22 | 3.90 | 3,921,943 | 0 | 0 | 0 | 2/19 |
| 2 / off | 83 | 41 | 39 | 33.13 | 6.70 | 9,271,354 | 13 | 13 | 0 | 3/19 |
| 2 / on | 83 | 24 | 29 | 20.09 | 3.84 | 3,428,975 | 0 | 0 | 0 | 1/19 |

Previously capped subset: **19 unique task IDs**, the union of historical empty-cap tasks; fixed before new measurement. Counts use all attempted tasks; ungraded cells fail closed. Calls and tokens exclude unavailable accounting, so token totals are lower bounds if accounting is missing. Empty cap hits exclude call-12 terminal returns. Crashes means non-JSON process failures; structured errors are retained separately below.

off-r1: 83/83 judged; 81/83 accounting rows; 13 reached call 12; 2 execution/transport errors; 0/2 ungraded A/B; 0 triggered tasks (0 triggers), 0 best-effort returns, 11 blocked. Redacted trajectory answers: 1; missing trajectories: 1; trajectory consistency errors: 0.

on-r1: 83/83 judged; 82/83 accounting rows; 0 reached call 12; 1 execution/transport errors; 0/0 ungraded A/B; 53 triggered tasks (93 triggers), 40 best-effort returns, 13 blocked. Redacted trajectory answers: 0; missing trajectories: 0; trajectory consistency errors: 0.

off-r2: 83/83 judged; 83/83 accounting rows; 16 reached call 12; 0 execution/transport errors; 0/3 ungraded A/B; 0 triggered tasks (0 triggers), 0 best-effort returns, 11 blocked. Redacted trajectory answers: 0; missing trajectories: 0; trajectory consistency errors: 0.

on-r2: 83/83 judged; 82/83 accounting rows; 0 reached call 12; 1 execution/transport errors; 0/0 ungraded A/B; 52 triggered tasks (89 triggers), 37 best-effort returns, 11 blocked. Redacted trajectory answers: 2; missing trajectories: 0; trajectory consistency errors: 0.

Complete two-repeat gate: True. Default gate passed: False.
