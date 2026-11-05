| Repeat / arm | Rows /83 | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| off-r1 | 83 | 36/83 | 42/83 | 32.49 | 6.00 / 577 | 85,367.00 / 9,898,227 | 9,898,227 | 0 | 0 | 0/83 | 82/83 |
| on-r1 | 83 | 30/83 | 36/83 | 33.23 | 8.00 / 620 | 55,760.00 / 5,135,768 | 692,909 | 4,442,859 | 46,564,768 | 76/83 | 81/83 |
| off-r2 | 0 | 0/0 | 0/0 | unknown | unknown / 0 | unknown / 0 | 0 | 0 | 0 | 0/0 | 0/0 |
| on-r2 | 0 | 0/0 | 0/0 | unknown | unknown / 0 | unknown / 0 | 0 | 0 | 0 | 0/0 | 0/0 |

Subsets are selected by **on-arm** trigger state, then paired to the same task IDs off. Unknown trigger state is excluded from subsets; the overall trigger fraction is a lower bound when state is unknown. All attempted tasks, including blocks/errors, stay in the main denominator. Tokens include cached input and output; usage totals are lower bounds where CLI JSON is missing.

| Repeat | Triggered pairs | B off | B on | Non-triggered pairs | Median wall off | Median wall on | Delta s |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 76 | 38 | 32 | 5 | 30.41 | 8.58 | -21.83 |
| 2 | 0 | 0 | 0 | 0 | unknown | unknown | unknown |

Default decision: **OFF: required two-repeat gate failed or is incomplete**.

off-r1: 1 execution errors; 1 unknown usage/trigger rows; 0 vision transport/capture errors; 0 calls without provider usage; 0 rejected action formats; 18 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.29.

on-r1: 2 execution errors; 2 unknown usage/trigger rows; 4 vision transport/capture errors; 0 calls without provider usage; 55 rejected action formats; 15 runs reaching 12 calls; 23 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load 1.30.

off-r2: 0 execution errors; 0 unknown usage/trigger rows; 0 vision transport/capture errors; 0 calls without provider usage; 0 rejected action formats; 0 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load unknown.

on-r2: 0 execution errors; 0 unknown usage/trigger rows; 0 vision transport/capture errors; 0 calls without provider usage; 0 rejected action formats; 0 runs reaching 12 calls; 0 vision-step caps; 0 unjudged rows; 0 ungraded judge cells; median host load unknown.
