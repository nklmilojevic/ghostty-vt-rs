{
  description = "ghostty-vt-rs: Rust bindings for libghostty-vt";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  # Rust at the version CI uses (.github/workflows/ci.yml), rather than nixpkgs' rustc.
  inputs.rust-overlay = {
    url = "github:oxalica/rust-overlay";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems =
        f:
        lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
    in
    {
      # Everything needed to build libghostty-vt from source and regenerate the bindings
      # (README: "Moving to another Ghostty commit"): `nix develop`, or `direnv allow`.
      devShells = forAllSystems (
        pkgs:
        let
          inherit (pkgs.stdenv.hostPlatform) isDarwin;
          rustToolchain = pkgs.rust-bin.stable."1.100.1".default.override {
            extensions = [
              "clippy"
              "rustfmt"
              "rust-src"
            ];
            # examples/wasm_smoke.rs, and the iOS libraries CI builds on macOS.
            targets = [
              "wasm32-unknown-unknown"
            ]
            ++ lib.optionals isDarwin [
              "aarch64-apple-ios"
              "aarch64-apple-ios-sim"
            ];
          };
          # On macOS there is no Nix compiler or SDK: cargo links, Zig builds and bindgen parses
          # the headers with Xcode's clang and SDK.
          mkShell = if isDarwin then pkgs.mkShellNoCC else pkgs.mkShell;
        in
        {
          default = mkShell (
            {
              packages = with pkgs; [
                zig_0_17
                just
                # scripts/wasm-smoke.mjs
                nodejs
                pkg-config
              ];
              # On PATH rather than in packages: as a package, the toolchain brings Nix's clang
              # and cc-wrapper with it on macOS.
              shellHook = ''
                export PATH=${rustToolchain}/bin:$PATH
              ''
              + lib.optionalString isDarwin ''
                unset DEVELOPER_DIR SDKROOT MACOSX_DEPLOYMENT_TARGET NIX_CFLAGS_COMPILE NIX_LDFLAGS
              '';
            }
            // lib.optionalAttrs (!isDarwin) {
              # bindgen (the gen-bindings tool)
              LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
            }
          );
        }
      );

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
