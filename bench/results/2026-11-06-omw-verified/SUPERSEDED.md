Superseded development attempt, not the verified sample.

The harness initially recorded release binary SHA-256
49d61358c62b6ccb66d7582a2931868b6513fe1401a90ef46fba320a4ee099ec.
Concurrent `cargo test --workspace --release` rebuilt the CLI to
697fa5b7388d5a197de9a1e451ca0c90d00238d580ddc37cd822a86fa951627a.
The harness was stopped after six terminal attempts, during the first Best Buy
attempt; the owned browser was stopped. These raw artifacts are retained,
unjudged. The entire four-task, two-arm matrix is rerun unconditionally after
build checks, using label `omw-verified-release`, without selecting by outcome.
