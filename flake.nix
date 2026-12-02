{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
    in
    {
      devShells.x86_64-linux.default = pkgs.mkShell rec {
        packages = with pkgs; [
          cargo
          clippy
          rust-analyzer
          rustfmt
          rustc
          python3
          openssl
        ];

        buildInputs = with pkgs; [
          pkg-config
        ];
      };
    };
}
