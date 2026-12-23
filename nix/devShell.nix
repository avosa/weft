{
  mkShell,
  lib,
  stdenv,
  callPackage,
  git,
  jq,
  curl,
  alejandra,
  shellcheck,
}:
mkShell {
  name = "weft";
  # rust is the official release binary at the version .rust-version pins, by digest, because
  # the gate's lint wall is exact to a version; tools/toolchain-sync serves a machine with no
  # Nix. The iOS and Android checks build with the system's own Xcode and JDK.
  packages = [
    (callPackage ./rust.nix {})
    git
    jq
    curl
    alejandra
    shellcheck
  ];

  shellHook = lib.optionalString stdenv.hostPlatform.isDarwin ''
    unset SDKROOT DEVELOPER_DIR NIX_CC NIX_CFLAGS_COMPILE NIX_LDFLAGS LD CC CXX CFLAGS CPPFLAGS LDFLAGS
    export PATH=$(echo "$PATH" | awk -v RS=: -v ORS=: '$0 !~ /xcrun/ || $0 == "/usr/bin" {print}' | sed 's/:$//')
  '';
}
