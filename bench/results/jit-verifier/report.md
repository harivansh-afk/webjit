Recorded returns: n=20, median 224.2 ms, agreement 16/20 (80%), input tokens 50382, median input tokens 2279, cached 0, cache writes 32412, estimated cost $0.005849.

| Recorded task | Judge B | Verifier | Agree | Latency ms |
|---|---:|---:|---:|---:|
| 005be9dd91c95669d6ddde9ae667125c | 0 | 0 | 1 | 660.4 |
| 0632e496d37badee0350dad358f047c5 | 1 | 1 | 1 | 208.6 |
| 16200f51d63f0a47a58fa17acd49e368 | 1 | 1 | 1 | 257.7 |
| 180ed2ec377ef3a4af9035a21522091a | 1 | 1 | 1 | 212.3 |
| 1fc28d91d25ccd1c6ba268101326a654 | 1 | 1 | 1 | 133.4 |
| 20a460a8fe1971b84411c5b1e6ac4186 | 1 | 0 | 0 | 151.7 |
| 23204728192da9f73197a613d9681c18 | 1 | 1 | 1 | 168.5 |
| 246d654fab7c31d9651007e39e75f74f | 0 | 0 | 1 | 218.5 |
| 2532fd402d3c741b79894e6ff2269f53 | 1 | 1 | 1 | 248.2 |
| 26810ed9c123a62992e3eed31db3c5ee | 1 | 0 | 0 | 229.8 |
| 26a0e5c21c145dd8448aa92f35bec5ea | 1 | 1 | 1 | 182.4 |
| 271b36efd4346721b5542488ff997042 | 0 | 0 | 1 | 250.7 |
| 29526b17a32485742b5ab63507e99417 | 1 | 1 | 1 | 144.4 |
| 29b7372d5a3884a2ba831af2d117af3c | 0 | 1 | 0 | 375.5 |
| 34992feb69eb8e788faa06868b365c49 | 0 | 0 | 1 | 203.7 |
| 34ccd15a8ea8fd3895af83f5ccf62369 | 1 | 1 | 1 | 233.2 |
| 3621b099326c7aebd2e2dac6be3b52d1 | 1 | 1 | 1 | 248.4 |
| 3ec0f6138d37fadcb989347a6088ec45 | 0 | 1 | 0 | 214.3 |
| 4091bdd3fa64a5b0d912bc08eaf9c824 | 1 | 1 | 1 | 316.3 |
| 461ab9b0c7b20ac5f912704480979c65 | 0 | 0 | 1 | 615.3 |

| BDU_VERIFY | Judge A | Judge B | Median wall s | Recorded model calls (total) |
|---|---:|---:|---:|---:|
| off | 8/20 | 8/20 | 39.95 | 137 |
| on | 10/20 | 11/20 | 43.25 | 142 |

| Task | Off B | On B | Last verifier | Agreement with on B |
|---|---:|---:|---|---|
| 828c2d98616a9478d5864d847d5a1b28 | 0 | 1 | 1 | 1 |
| 3ec0f6138d37fadcb989347a6088ec45 | 0 | 0 | 1 | 0 |
| 99daaed9a83c266341d28aa40067d376 | 0 | 0 | not reached | n/a |
| 2207bb4f21786690cfed20b37253fb8b | 0 | 1 | 1 | 1 |
| 2532fd402d3c741b79894e6ff2269f53 | 1 | 1 | 1 | 1 |
| c3307a70bb12ebf56cc9ec926b368f15 | 1 | 0 | 1 | 0 |
| 271b36efd4346721b5542488ff997042 | 0 | 0 | 0 | 1 |
| 92160852a6bbbc165cee4e14ab0b1d59 | 0 | 1 | 1 | 1 |
| d71be72aa25c3eab8eea47a0e60382e2 | 0 | 0 | not reached | n/a |
| 23204728192da9f73197a613d9681c18 | 0 | 1 | 1 | 1 |
| 005be9dd91c95669d6ddde9ae667125c | 0 | 0 | not reached | n/a |
| 7b182a5087347d494b48a29dbc0f1d3e | 1 | 1 | 1 | 1 |
| 26a0e5c21c145dd8448aa92f35bec5ea | 0 | 1 | 1 | 1 |
| c09721cc937d4dcfb391a0bc2c574b28 | 1 | 0 | 0 | 1 |
| 662ae0f2d3ac851dbcdd245f908277e3 | 0 | 0 | not reached | n/a |
| 34992feb69eb8e788faa06868b365c49 | 1 | 1 | 1 | 1 |
| b6d10e9bd19b4009a02dea0e98f4e1ae | 0 | 0 | 1 | 0 |
| 180ed2ec377ef3a4af9035a21522091a | 1 | 1 | 1 | 1 |
| 29526b17a32485742b5ab63507e99417 | 1 | 1 | 1 | 1 |
| f00e7accfb4a5e09680bdb326e6274ad | 1 | 1 | 1 | 1 |

Last attempted return agreement: 13/16; unavailable/not reached excluded only from agreement, never from gate denominator.
Gate held: True; wall ratio 1.0827 (+8.27%).
off: judge errors {'judge_a': 0, 'judge_b': 1}.
off: row errors 1, exhausted call cap 4, verifier attempts 0, unavailable 0.
on: judge errors {'judge_a': 0, 'judge_b': 0}.
on: row errors 0, exhausted call cap 6, verifier attempts 30, unavailable 0.
Live verifier median latency 386.9 ms; rejected attempted returns 13.
