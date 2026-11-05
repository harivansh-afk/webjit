| Repeat / arm | Rows | Judge A | Judge B | Median wall s | Calls median / total | Tokens median / total | Usage rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| off-r1 | 83/83 | 37/83 | 46/83 | 26.61 | 6.0 / 529 | 72891.5 / 8684278 | 80/83 |
| n2-r1 | 83/83 | 32/83 | 35/83 | 42.03 | 5 / 444 | 59875 / 7198019 | 81/83 |
| off-r2 | 52/83 | 27/52 | 24/52 | 25.61 | 6.0 / 337 | 72513.0 / 5004875 | 52/52 |
| n2-r2 | 52/83 | 23/52 | 25/52 | 39.19 | 4.0 / 276 | 45164.5 / 4321254 | 52/52 |

Consistency uses the same tasks present in all four arm/repeat datasets; missing judgments fail closed.

| Arm | Paired tasks | A both / at least once | B both / at least once |
|---|---:|---:|---:|
| off | 52/83 | 17 / 30 | 19 / 31 |
| n2 | 52/83 | 14 / 28 | 19 / 27 |

Repeat 1: recorded total token ratio 0.8288563539766921; matched first-call token ratio 1.2070243370498894; matched-usage ratio 0.8175976172112408 over 80 tasks.

Repeat 2: recorded total token ratio 0.863408976248158; matched first-call token ratio 1.2008071215792053; matched-usage ratio 0.863408976248158 over 52 tasks.

Default decision: OFF (gate failed or incomplete)

off-r1: outcomes={None: 80}; winners={'None': 80}; candidate statuses={}; alternatives={'0': 80}; incidents={}.
Race outcome B={'won': {'rows': 0, 'passes': 0}, 'all-deopt': {'rows': 0, 'passes': 0}}.
Errors=3; incomplete=15; capped=13; usage missing=3; judge errors=2; unjudged=0; cleanup errors=0; median load=10.51.

n2-r1: outcomes={'all-deopt': 63, 'won': 18}; winners={'None': 63, '2': 11, '1': 7}; candidate statuses={'deopt': 134, 'cancelled': 10, 'done': 18}; alternatives={'2': 81}; incidents={'shared_storage_notification': 30453}.
Race outcome B={'won': {'rows': 18, 'passes': 5}, 'all-deopt': {'rows': 63, 'passes': 30}}.
Errors=2; incomplete=13; capped=13; usage missing=2; judge errors=0; unjudged=0; cleanup errors=0; median load=11.51.

off-r2: outcomes={None: 52}; winners={'None': 52}; candidate statuses={}; alternatives={'0': 52}; incidents={}.
Race outcome B={'won': {'rows': 0, 'passes': 0}, 'all-deopt': {'rows': 0, 'passes': 0}}.
Errors=0; incomplete=6; capped=9; usage missing=0; judge errors=0; unjudged=0; cleanup errors=0; median load=5.04.

n2-r2: outcomes={'all-deopt': 42, 'won': 10}; winners={'None': 42, '1': 5, '2': 5}; candidate statuses={'deopt': 90, 'done': 10, 'cancelled': 4}; alternatives={'2': 52}; incidents={'shared_storage_notification': 17533}.
Race outcome B={'won': {'rows': 10, 'passes': 2}, 'all-deopt': {'rows': 42, 'passes': 23}}.
Errors=0; incomplete=7; capped=7; usage missing=0; judge errors=1; unjudged=0; cleanup errors=0; median load=5.08.
