{
  inputs = {
    nixpkgs.url = "nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    nixpkgs,
    flake-utils,
    fenix,
    crane,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = import nixpkgs {inherit system;};
      inherit (pkgs) lib;

      fenixToolchain = fenix.packages.${system}.toolchainOf {
        channel = "nightly";
        date = "2025-06-23";
        sha256 = "sha256-UAoZcxg3iWtS+2n8TFNfANFt/GmkuOMDf7QAE0fRxeA=";
      };

      craneLib = (crane.mkLib pkgs).overrideToolchain (_:
        fenixToolchain.withComponents [
          "rustc"
          "cargo"
          "rustfmt"
          "clippy"

          "rust-src"
          "rustc-dev"
          "llvm-tools-preview"
        ]);

      inherit (craneLib) devShell cleanCargoSource buildPackage buildDepsOnly;
      inherit (lib.strings) makeLibraryPath;

      commonArgs = {
        src = cleanCargoSource ./.;
        strictDeps = true;
      };

      cargoArtifacts = buildDepsOnly commonArgs;

      package = buildPackage (commonArgs
        // {
          inherit cargoArtifacts;
        });

      shell = devShell {
        name = "";

        packages = [
          fenixToolchain.rust-analyzer
        ];

        LD_LIBRARY_PATH = makeLibraryPath (with pkgs; [
          expat
          fontconfig
          freetype
          freetype.dev
          libGL
          pkg-config
          xorg.libX11
          xorg.libXcursor
          xorg.libXi
          xorg.libXrandr
          wayland
          libxkbcommon

          stdenv.cc.cc.lib
        ]);
      };
    in {
      devShells.default = shell;
      packages.default = package;
    });
}
