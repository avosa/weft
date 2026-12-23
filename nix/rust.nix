# The pinned Rust as the official release binary, fetched by the digest static.rust-lang.org
# publishes: the same bytes tools/toolchain-sync installs. nixpkgs tracks its own Rust and lags a
# patch release, and the gate's lint wall is exact to a version.
{
  lib,
  stdenvNoCC,
  fetchurl,
}: let
  version = lib.fileContents ../.rust-version;
  # Keyed by version so a moved pin with no digests here fails the shell rather than fetching on
  # trust. Digests are the .tar.xz.sha256 files beside each archive.
  digests = {
    "1.100.0" = {
      aarch64-darwin = "68ba729fe20df0f74309ef55ffbe518fc982177f327651b06112ef11e8e1de0d";
      x86_64-darwin = "7669d8521e663c012d3f44081b5419112f329cafd5cfbdd3b9c24c14ba9eadbb";
      x86_64-linux = "98ee6bec240e1cfe944f17e7092412dc5ef6e008484bb668c6936d35a7d15acd";
      aarch64-linux = "a21f6a21818df07c1e2e7addb570af5444b3fa9dd61e3a207f4fb1c5a5e665c9";
    };
  };
  system = stdenvNoCC.hostPlatform.system;
  # nix's system names against the release channel's triples.
  triples = {
    aarch64-darwin = "aarch64-apple-darwin";
    x86_64-darwin = "x86_64-apple-darwin";
    x86_64-linux = "x86_64-unknown-linux-gnu";
    aarch64-linux = "aarch64-unknown-linux-gnu";
  };
  triple =
    triples.${system}
    or (throw "rust.nix: no pinned Rust for ${system}; the shell covers ${lib.concatStringsSep ", " (builtins.attrNames triples)}, and Windows is served by tools/toolchain-sync");
  digest =
    digests.${version}.${system}
    or (throw "rust.nix: .rust-version pins ${version}, and no digest for ${system} is recorded; add the one from https://static.rust-lang.org/dist/rust-${version}-${triple}.tar.xz.sha256");
in
  stdenvNoCC.mkDerivation {
    pname = "rust";
    inherit version;
    src = fetchurl {
      url = "https://static.rust-lang.org/dist/rust-${version}-${triple}.tar.xz";
      sha256 = digest;
    };
    # The release archive is a set of components with their own installers. Copying each
    # component's payload into one prefix is what rustup's own install does, without rustup.
    # Each component in the release archive is a directory with its own manifest; merging the
    # ones the gate needs into one prefix is what rustup's own install does, without rustup.
    dontConfigure = true;
    dontBuild = true;
    dontFixup = true;
    installPhase = ''
      mkdir -p $out
      for component in rustc cargo rust-std-${triple} rustfmt-preview clippy-preview; do
        [ -d "$component" ] || { echo "rust: $component is missing from the archive" >&2; exit 1; }
        cp -R "$component"/. "$out"/
      done
      rm -f $out/manifest.in
      test -x $out/bin/rustc
      test -x $out/bin/cargo
      test -x $out/bin/rustfmt
      test -x $out/bin/clippy-driver
    '';
    meta = {
      description = "The Rust toolchain, the release binary at the version .rust-version pins";
      homepage = "https://www.rust-lang.org";
      license = [lib.licenses.mit lib.licenses.asl20];
      platforms = builtins.attrNames triples;
    };
  }
