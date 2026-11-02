# chromium-agent

Work in progress: expose Chromium 149's renderer actor through a Chrome DevTools
`Agent` domain, with opt-in bdu routing (`BDU_ENGINE=agent`).

Source: nixpkgs `chromium.browser.chromiumDeps.src` (149.0.7827.114).
The source is extracted outside the checkout at `/home/rathi/chromium-src`.

Build and runtime results will be recorded here after verification. No successful
build, background-input behavior, benchmark result, or settle latency is claimed yet.
