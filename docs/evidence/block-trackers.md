# Tracker blocking as a settle lever (2026-11-03, overnight)

`BDU_BLOCK=1` applies `Network.setBlockedURLs` with a built-in list of ad,
analytics and tag-manager hosts (`crates/cdp/src/lib.rs`, `BLOCKED_URL_PATTERNS`)
on every attached page. Question: does removing tracker traffic let real pages
reach quiescence sooner on the first navigate, which is a third of wall time?

Setup: patched Chromium 149 (build 2 store path), fresh profile, headful Wayland
window off-screen, port 19224, nothing else on it. `bdu open <url>` wall time
measured around the process, arms alternated per site, three trials, medians.
Host load average was 45 on 20 cores (Chromium build 3 and three benchmark
workers running), so absolute numbers are inflated; the pairing is what counts.
Raw rows: `block-trackers.jsonl`.

| site | blocking off | blocking on | delta |
|---|---:|---:|---:|
| justice.gov | 1.13 s | 1.01 s | -0.1 s |
| macys.com | 5.53 s | 5.16 s | -0.4 s |
| bestbuy.com | 5.31 s | 5.33 s | 0 |
| ups.com | 5.04 s | 3.81 s | -1.2 s |
| thumbtack.com | 5.63 s | 5.59 s | 0 |
| drugs.com | 5.22 s | 3.57 s | -1.6 s |
| cnn.com | 5.60 s | 4.78 s | -0.8 s |
| amazon.com | 3.44 s | 3.31 s | -0.1 s |

Reading: seven of eight sites sit at the 5 s settle cap with blocking off. With
blocking on, four come down by 0.4-1.6 s and three stay capped. Trackers are
part of the reason modern pages never go quiet for 200 ms, but not the main
one: first-party scripts, carousels and lazy images keep mutating regardless.
The cap, and the quiet-detector definition behind it, is the cost. That is the
read-settle work (wait where the program reads, cheap settle after actions),
and the native `Agent.waitStable` in the patched browser.

Decision: keep `BDU_BLOCK` available, default off. It stacks with the other
settle work and costs nothing in correctness on these eight loads, but whether
blocked scripts change page content on any Easy-split task is unmeasured, so
it does not turn on by default until the Easy split is run with it.
