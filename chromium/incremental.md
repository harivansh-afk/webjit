# Persistent Chromium development build

The source, objects, ccache and frozen Nix environment live outside the repository
at `/home/rathi/chromium-build`; nothing under that directory is tracked by Git.
The priming worktree is `.worktrees/chromium-incremental`, based on main `cc6756f`.
The same build script is retained on `chromium-agent` so this workflow ships with PR #4.
The sibling `.worktrees/chromium-agent` supplies the patched Chromium derivation.

## Commands

After the existing Chromium Nix build finishes:

```sh
cd /home/rathi/Documents/Git/browser-dom-use/.worktrees/chromium-incremental
CHROMIUM_AGENT_REV=d0f5398e1ec5e8008c86dbdac69ca1270acd59dd \
  ./chromium/dev-build.sh setup > /tmp/chromium-incremental-setup.log 2>&1
bash -c 'time -p ./chromium/dev-build.sh' > /tmp/chromium-incremental-full.log 2>&1
```

`setup` freezes the agent flake, records its derivation, realizes pinned nixpkgs'
ccache, captures `nix print-dev-env <frozen-flake>#chromium-agent.browser`,
and enters that captured profile with `nix develop`. It runs the
actual derivation's unpack, patch (including npm hooks and postPatch) and configure
phases once. This obtains Chromium **149.0.7827.114**, all DEPS, every nixpkgs patch
and `0001-agent-cdp-domain.patch`; it does not use the incomplete source-only tree
at `/home/rathi/chromium-src`.

The evaluated derivation and original GN args are saved in `derivation.json` and
`derivation-gn-args`. `src/out/Release/args.gn` contains the generated settings.
The sole GN change is `cc_wrapper="ccache"`. In particular, `is_official_build=true`,
`symbol_level=0`, `blink_symbol_level=0`, `chrome_pgo_phase=0` and the unbundle
compiler toolchain stay as defined by the pinned nixpkgs expression and
`chromium-agent/chromium/default.nix`. Component builds stay disabled to preserve
the production configuration and avoid an unverified behavior change.

Subsequent changes require only:

```sh
# Edit the persistent source, not a Nix store path:
$EDITOR /home/rathi/chromium-build/src/chrome/browser/devtools/protocol/agent_handler.cc
./chromium/dev-build.sh
```

The build runs `nice -n 15` and `ninja -C out/Release -j 14 chrome` in the frozen
Nix environment. CPU affinity also limits linker worker pools to those 14 cores.
`CHROMIUM_BUILD_JOBS` can lower the parallelism (maximum 14).
`CHROMIUM_BUILD_ROOT` overrides the persistent root; `CHROMIUM_AGENT_WORKTREE`
overrides the sibling derivation location during setup. `CHROMIUM_AGENT_REV`
selects a specific committed revision (otherwise setup freezes its current HEAD).
The measured build pins build 3's commit above, including the callback ownership
repair, rather than following later patches from the concurrent agent thread. Setup refuses to overwrite
an existing tree. No unpacking, patching or GN regeneration happens during normal
rebuilds unless Ninja detects a changed GN input. ccache is local, capped at 50 GB.
Do not change compiler flags or the environment for a one-file handler edit.

Changes in the persistent tree do not automatically update the versioned patch.
Port intentional edits back to the agent patch before requesting a Nix release.
Do not remove or garbage-collect the environment and ccache profile roots while
using the tree.

## Measurements and acceptance

The priming full build finished on 2026-11-03 at 11:24 UTC. After verifying that
no Ninja process remained, patch 0002 applied cleanly with `patch -p1` over 0001.
The measured command, from the chromium-incremental worktree, was:

```sh
bash -c 'time -p ./chromium/dev-build.sh' > /tmp/chromium-agent-act-incremental.log 2>&1
```

It passed in **104.54 s wall time** (233.29 s user, 26.11 s system), 37 Ninja
steps. The PDL/config change regenerated protocol sources and rebuilt their
DevTools consumers, the handler, Chrome session/browser integration and debugger
API, then archives and the ThinLTO Chrome link. This is broader than a handler-only
edit because the generated protocol headers changed, but did not rebuild the
56,436-step Chromium tree. The pinned compiler emitted its existing target-triple
warning; compilation and linking succeeded.

## Edit handler, rebuild, run acceptance

The persistent source now has patches 0001 and 0002. Do not apply 0002 again or
rerun setup. From the agent worktree:

```sh
cd /home/rathi/Documents/Git/browser-dom-use/.worktrees/chromium-agent
# Edit the persistent file, and port the intentional change to the versioned patch:
$EDITOR /home/rathi/chromium-build/src/chrome/browser/devtools/protocol/agent_handler.cc
# Commit and push the versioned patch/script changes before testing.
git add chromium/patches/0002-agent-act.patch
git commit -m "Update fused Agent handler"
git push origin chromium-agent
# Uses the same captured environment, 14-core affinity and ccache:
bash -c 'time -p ./chromium/dev-build.sh' > /tmp/chromium-handler-rebuild.log 2>&1
uv run chromium/incremental-act.py --accept-only
```

`--accept-only` requires port 19231 to be free, starts the raw dev binary with a
new temporary profile, supplies the Nix wrapper's `CHROME_DEVEL_SANDBOX` value,
and runs `verify.py --samples 5` followed by `verify-act.py`. It stops its owned
process group and removes the profile in `finally`, including on failure. No
sandbox-disabling flag is used. It never accesses ports 19222 or 19223. The fused
check covers hidden trusted clicks, repeated calls on one session, type/select,
navigation with destination APC, plus five samples per method on the fixture and
https://example.com/. Raw results live under `chromium/results/incremental-*`;
logs live at `/tmp/chromium-agent-act-incremental-{browser,native,acceptance}.log`.


Fused acceptance passed on 2026-11-03; both hidden pages delivered trusted
clicks and nonempty APC on all five samples per method. See README.md for the
comparison table and retained raw results. The owned browser is stopped.
