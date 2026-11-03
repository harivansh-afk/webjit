#!/usr/bin/env bash
# Persistent Chromium builds in the exact chromium-agent development environment.
set -euo pipefail
script=$(realpath "$0")
repo=$(dirname "$(dirname "$script")")
root=${CHROMIUM_BUILD_ROOT:-/home/rathi/chromium-build}
common=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)
agent=${CHROMIUM_AGENT_WORKTREE:-$(dirname "$common")/.worktrees/chromium-agent}
jobs=${CHROMIUM_BUILD_JOBS:-14}
[[ $jobs =~ ^[1-9][0-9]*$ ]] && (( jobs <= 14 )) || { echo 'CHROMIUM_BUILD_JOBS must be 1..14' >&2; exit 1; }

case ${1:-build} in
  setup)
    [[ ! -e $root/src && ! -e $root/environment ]] || { echo "Refusing to overwrite $root" >&2; exit 1; }
    mkdir -p "$root"
    # Freeze the agent flake and its lock, rather than following subsequent edits.
    rev=${CHROMIUM_AGENT_REV:-$(git -C "$agent" rev-parse HEAD)}
    nix flake metadata --json "git+file://$agent?rev=$rev" > "$root/flake.json"
    frozen=$(nix eval --impure --raw --expr "(builtins.fromJSON (builtins.readFile $root/flake.json)).path")
    printf '%s\n' "$frozen" > "$root/agent-flake"
    nix-store --realise "$frozen" --add-root "$root/flake-source" >/dev/null
    nix eval --raw "$frozen#chromium-agent.browser.drvPath" > "$root/browser-drv"
    nix derivation show "$(cat "$root/browser-drv")" > "$root/derivation.json"
    ccache=$(nix eval --impure --raw --expr "(builtins.getFlake \"$frozen\").inputs.chromium-nixpkgs.legacyPackages.\${builtins.currentSystem}.ccache.outPath")
    nix-store --realise "$ccache" --add-root "$root/ccache-package" >/dev/null
    cd "$root"
    nix print-dev-env "$frozen#chromium-agent.browser" --profile "$root/environment" > "$root/environment.sh"
    nix develop "$root/environment" --command bash "$script" _setup
    ;;
  _setup)
    # stdenv hooks are written for Bash without nounset.
    set +u
    # Child Bash loses the non-exported stdenv functions and hook arrays.
    # Restore the capture instead of re-sourcing setup (which doubles hooks).
    source "$root/environment.sh"
    cd "$root"
    export NIX_BUILD_CORES=$jobs
    export CCACHE_DIR="$root/ccache"
    export CCACHE_MAXSIZE=50G
    export PATH="$root/ccache-package/bin:$PATH"
    # This file deliberately stays outside Git (contains evaluated GN settings).
    printf '%s\n' "$gnFlags" > "$root/derivation-gn-args"
    export gnFlags="$gnFlags cc_wrapper=\"ccache\""
    configurePhase=${configurePhase/--args=\'/--args=\'cc_wrapper=\"ccache\" }
    runPhase unpackPhase
    cd "$root/src"
    runPhase patchPhase
    for phase in ${preConfigurePhases:-}; do
      runPhase "$phase"
    done
    runPhase configurePhase
    cp "$buildPath/args.gn" "$root/args.gn"
    printf '%s\n' "$SOURCE_DATE_EPOCH" > "$root/source-date-epoch"
    touch "$root/ready"
    ;;
  build)
    [[ -f $root/ready ]] || { echo 'Run chromium/dev-build.sh setup first' >&2; exit 1; }
    cd "$root"
    exec nice -n 15 nix develop "$root/environment" --command bash "$script" _build
    ;;
  _build)
    export NIX_BUILD_CORES=$jobs
    export CCACHE_DIR="$root/ccache"
    export CCACHE_MAXSIZE=50G
    export PATH="$root/ccache-package/bin:$PATH"
    cd "$root/src"
    export SOURCE_DATE_EPOCH
    SOURCE_DATE_EPOCH=$(cat "$root/source-date-epoch")
    # Linkers spawn their own worker pools. Affinity caps those as well as Ninja.
    allowed=$(sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' /proc/self/status)
    IFS=, read -ra ranges <<< "$allowed"
    cpus=()
    for range in "${ranges[@]}"; do
      first=${range%-*}
      last=${range#*-}
      for ((cpu=first; cpu<=last && ${#cpus[@]}<jobs; cpu++)); do
        cpus+=("$cpu")
      done
    done
    cpu_list=$(IFS=,; echo "${cpus[*]}")
    exec taskset -c "$cpu_list" ninja -C out/Release -j "$jobs" chrome
    ;;
  shell)
    cd "$root/src"
    exec nix develop "$root/environment"
    ;;
  *) echo 'Usage: chromium/dev-build.sh [setup|build|shell]' >&2; exit 2 ;;
esac
