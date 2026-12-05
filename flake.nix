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
          # resolving the shellous source and checking the snippets (`pnpm sync`, `pnpm check:snippets`)
          rustc
          cargo
          pkg-config
          wayland # wayland-sys probes wayland-client / wayland-egl with pkg-config
        ];
      };
    });
  };
}
