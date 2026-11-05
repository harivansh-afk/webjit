| Arm | Attempted | Judge A | Judge B | Median wall s | Calls median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | CLI usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| off | 83/83 | 41/83 | 41/83 | 29.75 | 6.00 / 564 | 9,112,919 | 0 | 0 | 0/83 | 82/83 |
| on | 83/83 | 27/83 | 41/83 | 34.03 | 7.00 / 622 | 1,129,391 | 4,481,875 | 43,643,474 | 73/83 | 83/83 |

Triggered subset (73 matched tasks): judge B **off 34, on 34**. Selected by on-arm trigger state, paired to the same IDs off.

On-arm trigger share: **88.0%** (all trigger states known). JSON format rejections: **7/457 (1.53%)**; **7 correction calls**. Every correction counts toward the 12-call/10-vision-call caps. Denominator is received vision replies, including correction replies; transport failures without a reply are separate.

Second-deopt trigger reasons: 47 missing-return deopts, 26 other deopts.

Non-triggered matched tasks: 10; median wall off 15.11 s, on 7.55 s, delta -7.56 s. This is a selected stochastic subset, not an isolated overhead measurement.

off: 1 execution errors; 1 rows without CLI accounting; 0 vision capture/transport/observation failures; 0 calls without provider usage; 17 tasks reaching 12 calls; 0 incomplete ten-vision-call caps; 0 unjudged rows; 0 ungraded judge cells (A: 0, B: 0); 17,006 legacy planner JPEG attachment bytes (retransmissions not counted).

on: 0 execution errors; 0 rows without CLI accounting; 7 vision capture/transport/observation failures; 0 calls without provider usage; 19 tasks reaching 12 calls; 13 incomplete ten-vision-call caps; 0 unjudged rows; 4 ungraded judge cells (A: 0, B: 4); 0 legacy planner JPEG attachment bytes (retransmissions not counted).

Observed judge B: off 41, on 41. Ungraded cells are failed closed, not treated as completed assessments.

Default: **OFF**. This revised design has one paired repeat; the original default-flip requirement needs improvement on two repeats plus the matched non-triggered timing gate. Earlier-design repeats cannot supply the second repeat. Errors/blocks/ungraded judgments remain in the attempted-task denominator; token/image totals exclude unknown usage and are lower bounds.
