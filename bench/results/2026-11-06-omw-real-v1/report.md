Added `webjit-real` and `agent-browser-real`: both attach to harness-launched headed stock Chromium, with independent persistent per-arm profiles. The original headless browser paths are unchanged. Owned stop now escalates SIGTERM after three seconds to SIGKILL, waits up to two more seconds, reaps when it is the parent, and clears stopped state. Harness cleanup failures are separate warnings and cannot change task execution status.

This run used private **Xvfb 21.1.22**, selected because neither DISPLAY nor WAYLAND_DISPLAY was present. Each browser used X11, a 1440×1000 window, a free loopback CDP endpoint, and its arm profile under `.local/bench/2026-11-06-omw-real-v1/profiles/`. Xvfb used `-displayfd`, `-screen 0 1440x1000x24 -nolisten tcp -noreset`; its reader stays open through cleanup. Browser flags are recorded per row. No headless, WebDriver, enable-automation, sandbox-disabling or stealth flags were added. A live attached-browser probe reported `navigator.webdriver=false` and a normal Chrome user agent. Native Wayland/existing X11 display paths were unavailable for live verification on this host.

Selected exactly **35** unique IDs from the saved `2026-11-06-omw-main-v1` judgments where `reached_captcha=true` for both arms. The selection file retains the rule, IDs, original verdicts and baseline manifest/hash. The measured matrix is cold, one repeat, two parallel task workers, with no task exclusions. Per-arm locks serialize persistent-profile access; cookies/consent persist across tasks within that arm.

Versions: 2.1.319 (Claude Code); agent-browser 0.41.2; Chromium 149.0.7827.114; agent and judge model `claude-opus-5-5`.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit-real | cold | 24/35 (69%) | 50.530 | 7.000 | 80464.000 | 0.135 | — |
| agent-browser-real | cold | 27/35 (77%) | 34.930 | 9.000 | 89715.000 | 0.113 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.
All recorded attempts count; no CAPTCHA, blocked or impossible-task exclusions. Agent metrics exclude judging.

| Arm | Phase | CAPTCHA / blocked | Impossible | Missing / errored judge |
|---|---|---:|---:|---:|
| webjit-real | cold | 4/35 | 1/35 | 0/35 |
| agent-browser-real | cold | 5/35 | 1/35 | 0/35 |

| Arm | Baseline blocked (selected cohort) | Headed blocked |
|---|---:|---:|
| webjit | 35/35 | 4/35 |
| agent-browser | 35/35 | 5/35 |

The comparison is for this selected 35-task cohort, not a new score over all 83 tasks. Baseline source was `6aa496c`; this worktree started at `867b8be`. Source changes between those commits and the judge text-cap correction mean this is not a controlled browser-only ablation. Both use the same installed browser/Claude versions and parallelism. These are initially clean persistent profiles, not a preauthenticated personal profile.

The sanity matrix uses all six requested tasks, cold, one repeat and parallelism two. Both headed and headless samples have zero execution errors and zero cleanup warnings. The headed webjit failure is `wiki-table`: the final answer omitted the expected `1991` while reporting the table had no release-year column. No retry replaces that failure.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit-real | cold | 5/6 (83%) | 7.867 | 2.000 | 6862.500 | 0.020 | — |
| agent-browser-real | cold | 6/6 (100%) | 12.191 | 3.000 | 20741.500 | 0.042 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

| Arm | Phase | Pass | Median wall (s) | Turns | Tokens | Cost ($) | Consistency |
|---|---|---:|---:|---:|---:|---:|---:|
| webjit | cold | 6/6 (100%) | 9.174 | 2.000 | 6859.500 | 0.021 | — |
| agent-browser | cold | 6/6 (100%) | 10.132 | 3.000 | 20580.500 | 0.041 | — |

Errors: 0. Medians include failures; unavailable metrics are omitted.

| Task | webjit-real (s) | webjit headless (s) | agent-browser-real (s) | agent-browser headless (s) |
|---|---:|---:|---:|---:|
| dropdown | 4.760 | 8.950 | 7.427 | 6.391 |
| checkboxes | 6.461 | 5.028 | 10.577 | 10.819 |
| books-price | 5.916 | 4.492 | 15.747 | 5.945 |
| dynamic-loading | 9.274 | 9.399 | 13.805 | 11.800 |
| form-multi | 10.384 | 10.012 | 8.891 | 9.444 |
| wiki-table | 12.552 FAIL | 13.652 | 15.557 | 13.688 |

Headed/headless median ratios are 0.858 for webjit (14.2% faster) and 1.203 for agent-browser (20.3% slower). Six tasks and one repeat show roughly comparable latency; they do not establish equal speed.

Judge evidence was already more than webjit final answers: `bench/judge.py` reads every assistant tool input and every matching tool result from the verbose Claude transcript, including look/do outputs. MCP result text blocks are now flattened before truncation, so JSON wrappers and escaped newlines cannot consume more of one arm's 12,000-character result budget. Both arms retain complete tool inputs and final answers, result error/truncation flags, and explicit omission markers for images. The parity regression uses identical multiline text as a Bash string and MCP text blocks and checks byte-for-byte equal bounded text.

Product program output was not changed. Baseline webjit had 252 `do` results: median extracted text length 1,934 characters; 36 were shorter than 250 characters. Some results contain substantial page/data/error evidence; concise successful/empty results can expose little intermediate evidence. In the new 35-task webjit-real cohort, 188 do results had median text length 5,486.5 characters and 19 were shorter than 250; all 35 look results had median length 7,960. The saved evidence-summary.json includes counts and short examples. The judge cannot treat the submitted Python program or an answer alone as proof of intermediate observations.

All browsers, Xvfb displays, agent-browser daemons and webjit processes launched from this worktree have exited. The saved `/proc` cleanup proof contains zero live processes and zero zombies. Port 19222 was never used. Persistent profiles remain under the gitignored `.local` directory; they are not committed.

Validation completed:

```text
cargo build --release                                      PASS
cargo test --workspace --release                           PASS: 203 passed, 0 failed, 79 ignored (37 test-result groups)
cargo clippy --workspace --all-targets -- -D warnings        PASS
cargo fmt --all                                            PASS
cargo fmt --all -- --check                                 PASS
uv run --script bench/test_measure.py                      PASS: 13 tests
uv run --script bench/test_browser_stop.py                 PASS: 1 test (SIGTERM ignored, SIGKILL, state cleared, repeated stop)
git diff --check                                           PASS
```

The 79 ignored tests were not run by the hermetic workspace command. The requested live benchmark runs and a separate 10/10 two-worker headed-launch stress check ran against stock Chromium.

Run commands (the 35 IDs are stored in `../omw-real-v1-selection.json`; every per-agent argv is in its result row):

```sh
export PATH=/nix/store/axv9b538bhvs2mi14i3k0b1g6xcci6js-xvfb-21.1.22/bin:$PATH
uv run --script bench/measure.py run --suite omw-easy --tasks 005be9dd91c95669d6ddde9ae667125c,180ed2ec377ef3a4af9035a21522091a,20a460a8fe1971b84411c5b1e6ac4186,23204728192da9f73197a613d9681c18,26810ed9c123a62992e3eed31db3c5ee,29526b17a32485742b5ab63507e99417,3dca7cbe7d086619d837ff9f5312cebc,4091bdd3fa64a5b0d912bc08eaf9c824,47b93b9e649eadeb8d96a6e3df715c2d,4e0f5561a76478da87995dee00b09572,4f903626f632586fe4728d6664947bab,5e1b8254c123c80178cc28e0afdb14f0,627f7a18d85f29a687234f1ade4585c2,75a1b5dcd2c28508a971d98d51fe5767,783ce6a3499fa7cf25bc12f8f0ecbbbb,7b182a5087347d494b48a29dbc0f1d3e,853afd530c72f4b00ffc32ae854efaf8,8f80e64e44e1fada018997b2fe869683,92160852a6bbbc165cee4e14ab0b1d59,9829f3087ab1f9c8eba6b6dd2b831d25,96afb3c51146b0c2a9c55f039a5ea6d6,99daaed9a83c266341d28aa40067d376,9bb63ad0e38d5691a618932a8b31c05a,9c97bab9c2abfb90a426cbe9addae8d0,9ef1a8972f375db59c0e6329e11b7939,9f1cba613830ca1c6a58f9498c06e679,a172a5d9ffaf5ef02bd550ec4fe24e6d,bbbc243b4f18a7a897f0bc84e11d293f,c3307a70bb12ebf56cc9ec926b368f15,c521933dad9c0ef9f1dfa2f38b8e4405,cad62d2be0c53f08a416457486b3db23,d7c955b47af68e01766fa86d0bee08a7,db1ffb5e60578597d1c3aa3c389ac7b1,e7f6cca9a8875f98fee3b711ead3a444,f00e7accfb4a5e09680bdb326e6274ad --arms webjit-real,agent-browser-real --phase cold --repeats 1 --parallel 2 --label omw-real-v1
uv run --script bench/measure.py judge bench/results/2026-11-06-omw-real-v1.jsonl
uv run --script bench/measure.py report bench/results/2026-11-06-omw-real-v1.jsonl
uv run --script bench/measure.py run --suite smoke --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table --arms webjit-real,agent-browser-real --phase cold --repeats 1 --parallel 2 --label real-smoke-v3
uv run --script bench/measure.py run --suite smoke --tasks dropdown,checkboxes,books-price,dynamic-loading,form-multi,wiki-table --arms webjit,agent-browser --phase cold --repeats 1 --parallel 2 --label real-smoke-headless-v1
```

The incomplete `real-smoke-v2` setup sample is retained separately with an explanation and contributes no rows to these final tables.

Task judgments (blocked means the judge's reached_captcha flag; impossible tasks remain in every denominator):

| Task ID | Site | webjit-real | agent-browser-real |
|---|---|---|---|
| 005be9dd91c95669d6ddde9ae667125c | www.qatarairways.com | FAIL | PASS |
| 180ed2ec377ef3a4af9035a21522091a | umich.edu | PASS | PASS |
| 20a460a8fe1971b84411c5b1e6ac4186 | www.stubhub.com | FAIL | BLOCKED |
| 23204728192da9f73197a613d9681c18 | www.mayoclinic.org | PASS | PASS |
| 26810ed9c123a62992e3eed31db3c5ee | www.accuweather.com | PASS | PASS |
| 29526b17a32485742b5ab63507e99417 | www.drugs.com | PASS | PASS |
| 3dca7cbe7d086619d837ff9f5312cebc | us.shein.com | IMPOSSIBLE | IMPOSSIBLE |
| 4091bdd3fa64a5b0d912bc08eaf9c824 | new.mta.info | PASS | PASS |
| 47b93b9e649eadeb8d96a6e3df715c2d | www.mayoclinic.org | PASS | PASS |
| 4e0f5561a76478da87995dee00b09572 | www.accuweather.com | PASS | PASS |
| 4f903626f632586fe4728d6664947bab | www.justice.gov | PASS | PASS |
| 5e1b8254c123c80178cc28e0afdb14f0 | seatgeek.com | PASS | PASS |
| 627f7a18d85f29a687234f1ade4585c2 | www.nba.com | PASS | PASS |
| 75a1b5dcd2c28508a971d98d51fe5767 | www.allrecipes.com | PASS | PASS |
| 783ce6a3499fa7cf25bc12f8f0ecbbbb | www.mayoclinic.org | PASS | PASS |
| 7b182a5087347d494b48a29dbc0f1d3e | www.adoptapet.com | PASS | PASS |
| 853afd530c72f4b00ffc32ae854efaf8 | www.accuweather.com | FAIL | PASS |
| 8f80e64e44e1fada018997b2fe869683 | www.reddit.com | PASS | PASS |
| 92160852a6bbbc165cee4e14ab0b1d59 | www.ups.com | PASS | PASS |
| 9829f3087ab1f9c8eba6b6dd2b831d25 | www.nba.com | FAIL | PASS |
| 96afb3c51146b0c2a9c55f039a5ea6d6 | www.merriam-webster.com | FAIL | FAIL |
| 99daaed9a83c266341d28aa40067d376 | boardgamegeek.com | BLOCKED | BLOCKED |
| 9bb63ad0e38d5691a618932a8b31c05a | www.google.com | BLOCKED | BLOCKED |
| 9c97bab9c2abfb90a426cbe9addae8d0 | www.macys.com | PASS | PASS |
| 9ef1a8972f375db59c0e6329e11b7939 | www.landwatch.com | BLOCKED | BLOCKED |
| 9f1cba613830ca1c6a58f9498c06e679 | www.redfin.com | PASS | PASS |
| a172a5d9ffaf5ef02bd550ec4fe24e6d | www.drugs.com | PASS | PASS |
| bbbc243b4f18a7a897f0bc84e11d293f | www.nba.com | FAIL | FAIL |
| c3307a70bb12ebf56cc9ec926b368f15 | www.drugs.com | PASS | PASS |
| c521933dad9c0ef9f1dfa2f38b8e4405 | www.accuweather.com | PASS | PASS |
| cad62d2be0c53f08a416457486b3db23 | www.adoptapet.com | PASS | PASS |
| d7c955b47af68e01766fa86d0bee08a7 | www.apartments.com | PASS | PASS |
| db1ffb5e60578597d1c3aa3c389ac7b1 | www.google.com | BLOCKED | BLOCKED |
| e7f6cca9a8875f98fee3b711ead3a444 | www.reddit.com | PASS | PASS |
| f00e7accfb4a5e09680bdb326e6274ad | www.accuweather.com | PASS | PASS |
