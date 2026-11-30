{ pkgs ? import <nixpkgs> {} }:

let
  projectName = "telemetry-dev-env";
  rustBacktrace = "1";
  logLevel = "info";

  cliTools = with pkgs; [
    ripgrep
    fd
    jq
    just
    tree
  ];

  compilers = with pkgs; [
    gcc
    pkg-config
  ];

  linuxExtras = pkgs.lib.optionals pkgs.stdenv.isLinux [
    pkgs.strace
    pkgs.bpftrace
  ];

  allPackages = cliTools ++ compilers ++ linuxExtras;
in
pkgs.mkShell {
  name = projectName;
  packages = allPackages;
  RUST_BACKTRACE = rustBacktrace;
  RUST_LOG = logLevel;
  shellHook = ''
    export ENV_READY=1
  '';
}
