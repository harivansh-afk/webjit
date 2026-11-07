Source: bench/results/2026-11-07-reliability-v1.jsonl
Model: sonnet; repeats: 5; parallel: 2; mode: run.

| Task | webjit pass | Wall median / p90 s | Tokens median | agent-browser pass | Wall median / p90 s | Tokens median |
|---|---:|---:|---:|---:|---:|---:|
| wiki-search | 4/5 | 327.4 / 600.4 | 27,705 | 3/5 | 13.8 / 18.8 | 28,762 |
| pypi-history | 4/5 | 12.2 / 14.0 | 14,788 | 5/5 | 21.2 / 37.2 | 58,916 |
| mdn-methods | 5/5 | 300.3 / 512.3 | 29,928 | 5/5 | 8.5 / 9.6 | 20,663 |
| books-next | 5/5 | 11.3 / 13.2 | 13,501 | 5/5 | 13.5 / 14.9 | 42,120 |
| books-travel | 5/5 | 9.9 / 12.5 | 13,696 | 5/5 | 9.4 / 13.3 | 25,899 |
| github-tag | 2/5 | 600.2 / 600.2 | 31,394 | 5/5 | 16.1 / 18.6 | 28,591 |
| hn-comment | 5/5 | 14.6 / 73.8 | 14,088 | 5/5 | 12.1 / 13.6 | 21,009 |
| docs-buffer | 5/5 | 12.2 / 13.3 | 9,984 | 5/5 | 15.7 / 17.9 | 36,583 |
| quotes-author | 5/5 | 8.7 / 10.2 | 8,850 | 5/5 | 8.6 / 9.4 | 20,344 |
| books-poetry | 5/5 | 10.0 / 17.2 | 14,072 | 5/5 | 10.3 / 13.8 | 27,843 |

webjit all-pass tasks 7/10; overall pass 45/50; agent-browser 48/50; wall ratio 0.98; token ratio 0.51 (webjit / agent-browser).
Gate: FAIL; missing runs: 0; execution errors: 4; backfill errors: 0; deopts: 39 (unavailable: 4).
Medians include failures; unavailable metrics omitted. p90 is nearest rank. Summary ratios divide pooled medians; missing repeats fail the gate.
