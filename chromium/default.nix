{ pkgs }:
# Patch the inner browser derivation and retain nixpkgs' runtime/sandbox wrapper.
pkgs.chromium.override {
  newScope = scope: pkgs.newScope (scope // {
    mkChromiumDerivation = args:
      (pkgs.chromium.mkDerivation args).overrideAttrs (old: {
        patches = (old.patches or [ ]) ++ [ ./patches/0001-agent-cdp-domain.patch ];
      });
  });
}
