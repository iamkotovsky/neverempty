{ pkgs, ... }:

{
  languages.rust = {
    enable = true;
    # Nightly is needed for Miri (`cargo miri test`).
    channel = "nightly";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
      "miri"
    ];
  };
}
