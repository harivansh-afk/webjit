{
  description = "bdu: a browser for agents that pays the model once per task";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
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
        chromium-agent = import ./chromium { inherit pkgs; };
        bdu = pkgs.rustPlatform.buildRustPackage {
          pname = "browser-dom-use";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config ];
          doCheck = false;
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
