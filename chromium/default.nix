{ pkgs, withAct ? false }:
# Patch the inner browser derivation and retain nixpkgs' runtime/sandbox wrapper.
pkgs.chromium.override {
  newScope = scope: pkgs.newScope (scope // {
    mkChromiumDerivation = args:
      (pkgs.chromium.mkDerivation args).overrideAttrs (old: {
        patches = (old.patches or [ ]) ++ [ ./patches/0001-agent-cdp-domain.patch ]
          ++ pkgs.lib.optionals withAct [ ./patches/0002-agent-act.patch ./patches/0003-agent-fetch.patch ./patches/0004-executor-robust.patch ];
        # Fail on handler API/codegen errors before the full 56k-step build.
        preBuild = (old.preBuild or "") + ''
          ninja -C "$buildPath" -j$NIX_BUILD_CORES obj/chrome/browser/devtools/devtools/agent_handler.o
        '';
      });
  });
}
