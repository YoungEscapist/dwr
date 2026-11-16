{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    cargo
    rustc
    clippy
    rustfmt
    pkg-config
    wayland-scanner
    rustPlatform.bindgenHook
  ];

  buildInputs = with pkgs; [
    wlroots_0_20
    wayland
    wayland-protocols
    libxkbcommon
    libinput
    pixman
    libdrm
    libxcb
    libxcb-wm
    xwayland
  ];
}
