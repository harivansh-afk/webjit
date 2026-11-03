{ browser }:
# Compile the actual handler with nixpkgs' generated headers and compiler flags.
# No browser linking, install, or runtime execution is needed.
browser.overrideAttrs (old: {
  pname = "chromium-agent-handler-check";
  outputs = [ "out" ];
  preBuild = "";
  buildPhase = ''
    runHook preBuild
    ninja -C "$buildPath" -j$NIX_BUILD_CORES obj/chrome/browser/devtools/devtools/agent_handler.o
    runHook postBuild
  '';
  installPhase = ''
    mkdir -p "$out"
    cp "$buildPath/obj/chrome/browser/devtools/devtools/agent_handler.o" "$out/agent_handler.o"
  '';
  dontFixup = true;
  postFixup = "";
})
