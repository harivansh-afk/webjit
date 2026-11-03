# Persistent Chromium development build

The source, objects, ccache and frozen Nix environment live outside the repository
at `/home/rathi/chromium-build`; nothing under that directory is tracked by Git.
The worktree is `.worktrees/chromium-incremental`, based on main `cc6756f`.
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

Pending the existing build 3 and the first persistent build. Times will be measured
on this host; no timings from the Nix builds are substituted for them.
