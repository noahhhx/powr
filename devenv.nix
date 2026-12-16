{ pkgs, lib, ... }:
let
  # winit dlopens these at runtime rather than linking them, so they
  # must be findable via LD_LIBRARY_PATH on NixOS.
  runtimeLibs = with pkgs; [
    wayland
    libxkbcommon
  ];
in
{
  languages.rust = {
    enable = true;
    channel = "stable";
  };

  env.LD_LIBRARY_PATH = lib.makeLibraryPath runtimeLibs;

  git-hooks.hooks = {
    clippy.enable = true;
  };
}
