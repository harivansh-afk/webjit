| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| off-r1 | 83 | 36/83 | 42/83 | 32.49 | 6.00 / 577 | 85,367.00 / 9,898,227 | 9,898,227 | 0 | 0 | 0/83 | 82/83 |
| on-r1 | 83 | 30/83 | 36/83 | 33.23 | 8.00 / 620 | 55,760.00 / 5,135,768 | 692,909 | 4,442,859 | 46,564,768 | 76/83 | 81/83 |
| off-r2 | 83 | 38/83 | 42/83 | 30.24 | 6.00 / 524 | 79,144.50 / 8,117,216 | 8,117,216 | 0 | 0 | 0/83 | 78/83 |
| on-r2 | 83 | 30/83 | 33/83 | 28.60 | 7.50 / 596 | 57,440.00 / 4,975,731 | 645,339 | 4,330,392 | 44,822,590 | 73/83 | 78/83 |

Subsets are selected by **on-arm** trigger state, then paired to the same task IDs off. Unknown trigger state is excluded from subsets; the overall trigger fraction is a lower bound when state is unknown. All attempted tasks, including blocks/errors, stay in the main denominator. Tokens include cached input and output; usage totals are lower bounds where CLI JSON is missing.

| Repeat | Triggered pairs | B off | B on | Non-triggered pairs | Median wall off | Median wall on | Delta s |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 76 | 38 | 32 | 5 | 30.41 | 8.58 | -21.83 |
| 2 | 73 | 38 | 31 | 5 | 10.43 | 7.36 | -3.07 |

Default decision: **OFF: required two-repeat gate failed or is incomplete**.

off-r1: 1 execution errors; 1 rows without CLI accounting; 0 vision transport/capture errors; 0 calls without provider usage; 14,368 legacy planner JPEG attachment bytes (retransmissions not counted); 0 rejected action formats; 18 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.29.

on-r1: 2 execution errors; 2 rows without CLI accounting; 4 vision transport/capture errors; 0 calls without provider usage; 0 legacy planner JPEG attachment bytes (retransmissions not counted); 55 rejected action formats; 15 runs reaching 12 calls; 23 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.30.

off-r2: 5 execution errors; 5 rows without CLI accounting; 0 vision transport/capture errors; 0 calls without provider usage; 68,288 legacy planner JPEG attachment bytes (retransmissions not counted); 0 rejected action formats; 13 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 3 ungraded judge cells; median host load 1.00.

on-r2: 5 execution errors; 5 rows without CLI accounting; 4 vision transport/capture errors; 0 calls without provider usage; 0 legacy planner JPEG attachment bytes (retransmissions not counted); 47 rejected action formats; 11 runs reaching 12 calls; 18 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.00.
