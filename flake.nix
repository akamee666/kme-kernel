{
  description = "Rust development environment for x86_64-unknown-none target";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.selectLatestNightlyWith (
          toolchain:
          toolchain.default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
            targets = [ "x86_64-unknown-none" ];
          }
        );

        unixBuildDeps = with pkgs; [
          grub2
          libisoburn
          qemu
          lld
          coreboot-toolchain.x64
          limine
          gnumake
        ];
      in
      {
        devShells.default = pkgs.mkShell {

          nativeBuildInputs = [
            unixBuildDeps
          ];

          buildInputs = with pkgs; [
            rustToolchain
            cargo-watch
            rust-analyzer
            python3
          ];

          shellHook = ''
            export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${pkgs.lib.makeLibraryPath unixBuildDeps}";
          '';
        };
      }
    );
}
