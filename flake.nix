{
  description = "AtCoder Rust environment (Rust 1.89.0)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system:
        f (import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        }));
    in
    {
      devShells = forAllSystems (pkgs:
        let
          # Makefile の `oj test` 用。
          # packages に python パッケージとして入れると setup hook が依存クロージャを
          # PYTHONPATH に export し、シェル内で起動する他の python ツール
          # （acc 経由の uv 版 oj など）を壊すため、自己完結の env にして PATH にだけ載せる。
          # lxml は AtCoder の HTML パースに必須（無いと oj download が Sample not found になる）。
          ojEnv = pkgs.python3.withPackages (ps: [
            ps.online-judge-tools
            ps.lxml
          ]);
        in
        {
          default = pkgs.mkShell {
            packages = [
              # 各問題ディレクトリの rust-toolchain.toml (channel = "1.89.0") に合わせる
              (pkgs.rust-bin.stable."1.89.0".default.override {
                extensions = [ "rust-src" "rust-analyzer" ];
              })
              # acc (atcoder-cli) 用。/nix/store は read-only なので
              # npm のグローバルインストール先は .direnv 配下に retarget する。
              pkgs.nodejs
            ];
            shellHook = ''
              # Nix の PATH は packages で指定したものだけになり、
              # /usr/bin ごと消えて git 等のシステムツールが見えなくなるため末尾に足し戻す。
              export PATH=${ojEnv}/bin:$PATH:/usr/bin:/bin

              # darwin の stdenv は DEVELOPER_DIR を nix の apple-sdk に向ける。
              # macOS の /usr/bin/git は実体ではなく xcrun 経由のシムなので、
              # git を含まない nix の SDK を指されると
              #   error: tool 'git' not found
              # になり magit 等が全滅する。Apple の Xcode を見に行かせる。
              # SDKROOT は残すので C のコンパイル/リンクは nix の SDK のままで壊れない。
              unset DEVELOPER_DIR

              # cargo のリンカを nix の cc に固定する。
              # Emacs などから起動すると PATH の順番が崩れ、Apple の /usr/bin/cc が先に来ることがある。
              # Apple の cc は NIX_LDFLAGS を読まず、nix の SDK には libiconv が無いので、
              # libc crate が要求する -liconv（proptest などが依存に持つ）が見つからずリンクに失敗する。
              export CARGO_TARGET_${pkgs.stdenv.hostPlatform.rust.cargoEnvVarTarget}_LINKER=${pkgs.stdenv.cc}/bin/cc

              export NPM_CONFIG_PREFIX="$PWD/.direnv/npm-global"
              export PATH="$NPM_CONFIG_PREFIX/bin:$PATH"
            '';
          };
        });
    };
}
