{
  description = "bdu: a browser for agents that pays the model once per task";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  inputs.chromium-nixpkgs.url = "github:NixOS/nixpkgs/3e41b24abd260e8f71dbe2f5737d24122f972158";

  outputs =
    { self, nixpkgs, chromium-nixpkgs }:
    let
      systems = [
        "aarch64-linux"
        "x86_64-linux"
        "aarch64-darwin"
      ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (pkgs: rec {
        default = bdu;
        chromium-agent = import ./chromium {
          pkgs = chromium-nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
        };
        chromium-agent-act = import ./chromium {
          pkgs = chromium-nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
          withAct = true;
        };
        chromium-agent-syntax = import ./chromium/syntax-check.nix {
          browser = chromium-agent-act.browser;
        };
        bdu = pkgs.rustPlatform.buildRustPackage {
          pname = "browser-dom-use";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config ];
          doCheck = false;
          env = pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            BDU_CHROMIUM_DEFAULT = "${chromium-agent}/bin/chromium";
          };
          postInstall = ''
            mkdir -p $out/share/bdu
            cp -r ${self}/skills $out/share/bdu/skills
          '';
          meta = {
            description = "A browser for agents that pays the model once per task";
            mainProgram = "bdu";
            license = pkgs.lib.licenses.mit;
          };
        };
      });
    };
}
