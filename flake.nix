{
  description = "Shellous website: Astro + Starlight + Svelte, with the Rustdoc API reference";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {nixpkgs, ...}: let
    systems = ["x86_64-linux" "aarch64-linux"];
    forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
  in {
    devShells = forAll (pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          # website
          nodejs_22
          pnpm
          # Rustdoc API reference (`pnpm build:api`)
          rustc
          cargo
          pkg-config
          wayland # wayland-sys probes wayland-client / wayland-egl with pkg-config
        ];
        shellHook = ''
          # Where the shellous Rust workspace lives (for the API reference).
          export SHELLOUS_SRC="''${SHELLOUS_SRC:-$PWD/../shellous}"
        '';
      };
    });
  };
}
