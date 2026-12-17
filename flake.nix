{
  description = "tui-runner - a TUI command launcher";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        inherit (pkgs) lib;
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "tui-runner";
          version = "0.1.0";

          src = lib.cleanSource ./.;
          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          meta = with lib; {
            description = "TUI command launcher";
            mainProgram = "tui-runner";
          };
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            rust-analyzer
          ];
        };
      }
    );
}
