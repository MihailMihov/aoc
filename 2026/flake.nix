{
  description = "Advent of Code 2026 Solutions";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    systems.url = "github:nix-systems/default/main";
  };

  outputs =
    { nixpkgs, systems, ... }:
    let
      forAllSystems =
        f: nixpkgs.lib.genAttrs (import systems) (system: f nixpkgs.legacyPackages.${system});
    in
    {
      formatter = forAllSystems (pkgs: pkgs.nixfmt-tree);

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            (pkgs.haskellPackages.ghcWithPackages (hp: [
              hp.sbv
            ]))
            pkgs.haskell-language-server
            pkgs.z3
          ];
        };
      });
    };
}
