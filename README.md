# atcoder-rust

AtCoder 用の Rust 競技プログラミング環境。自作ライブラリを `main.rs` から
`use` して解き、提出時には**使ったモジュールだけを 1 ファイルに束ねて**出力する。

## 必要環境

- Rust **1.89.0**（AtCoder の判定環境に合わせている）
  - rustup 利用時: `rust-toolchain.toml` で自動的に固定される
  - Nix 利用時: 同梱の `flake.nix` で rustc / cargo / rust-analyzer 1.89.0 と oj が入る（下記）

### Nix + direnv で環境構築

コンテスト用ルートディレクトリ（各タスクを作る場所）に、このテンプレートの flake を直接使う `.envrc` を置いて direnv を許可する。

あらかじめ、テンプレートの場所を環境変数 `ATCODER_RUST_TEMPLATE` に、コンテスト用ルートの場所を `ATCODER_RUST_ROOT` に入れておく（`~/.zshenv` など、公開しないファイルに書く。シェルの起動のたびに acc を呼ばないよう、絶対パスで書く）:

```sh
# acc config-dir が表示するディレクトリの下の atcoder-rust を書く
export ATCODER_RUST_TEMPLATE="<acc config-dir の出力>/atcoder-rust"
export ATCODER_RUST_ROOT="<コンテスト用ルート>"
```

そのうえで:

```sh
cat > "$ATCODER_RUST_ROOT/.envrc" <<'ENVRC'
use flake "${ATCODER_RUST_TEMPLATE:?ATCODER_RUST_TEMPLATE が未設定です（~/.zshenv で設定する）}"
source_env_if_exists .envrc.local
ENVRC
direnv allow "$ATCODER_RUST_ROOT"
```

変数が未設定なら、`.envrc` はメッセージを出して止まる（別の場所を代わりに使うことはしない）。GUI から起動したエディタは `~/.zshenv` を読まないことがあるので、変数を足したらエディタ側にも取り込む（Doom Emacs なら `doom env` を実行して再起動する）。

`flake.nix` をルートへコピーしないこと。Nix は flake を評価する前に flake のあるディレクトリを `/nix/store` にコピーし、git 管理外のディレクトリでは中身すべて（各タスクの `target/` を含む）が対象になる。テンプレートは git 管理なので、追跡しているファイルだけで済む。flake の変更もテンプレート 1 か所で全タスクに反映される。

direnv は親ディレクトリの `.envrc` を遡って見つけるため、ルート 1 か所に置けば配下の全タスクディレクトリで環境が自動で有効になる（`flake.nix` / `.envrc` は `template.json` の `static` に含めていない）。個人用の環境変数は同じ場所の `.envrc.local` に書く（git には含めない）。ジャッジの Rust バージョンが上がったときは `flake.nix` の `"1.89.0"` と `rust-toolchain.toml` を揃えて更新する。

## ディレクトリ構成

```
src/
├── main.rs          # 解答を書く場所（提出のエントリポイント）
├── lib.rs           # ライブラリのモジュール宣言
├── bin/
│   └── bundle.rs    # 提出用バンドラ
│
├── bsearch.rs       # 二分探索 / lower_bound / upper_bound / 4 方向の境界（Bound: bound_ge・bound_gt・bound_lt・bound_le）/ 前後の要素（neighbors）
├── cmp.rs           # chmax / chmin
├── cumsum.rs        # 累積和（cumsum）/ 区間和の取り出し（range_sum）/ 2 次元累積和（cumsum_2d・条件を 0/1 で載せる cumsum_2d_from_fn）/ 矩形和の取り出し（rect_sum・rect_sum_inclusive）
├── dir4.rs          # 上下左右の向き（Dir4 enum: ALL・step・to_char / from_char・opposite・delta・index。Hash 付きなので (r, c, Dir4) を pathfinding の状態にできる）
├── graph.rs         # 隣接リスト構築（build_undirected_graph・build_undirected_weighted_graph・有向 build_directed_graph）/ ワーシャル・フロイド（warshall_floyd）/ 部分木サイズ（subtree_sizes）/ 木 DP（tree_order・tree_dp）/ 木の直径（tree_diameter）。BFS・DFS・ダイクストラなどの探索は pathfinding を使う
├── grid.rs          # 入力の Vec<Vec<T>> 用: 目印のマスを探す（find_cell）/ 転置（transpose）。(r, c) 添字の盤面・近傍は pathfinding の Matrix を使う
├── imos.rs          # いもす法（1 次元 imos_1d / 2 次元 imos_2d（閉矩形）・imos_2d_half_open（半開矩形）・逐次加算用の Imos2D）。値の型は符号付き（i64 / i128 / f64 など）で generic
├── io.rs            # 出力ヘルパ（yn / print_lines / タプルの出力 format_tuples・print_tuples / format_grid・print_grid）
├── lazyseg.rs       # 遅延セグメント木（ac-library-rs の LazySegtree）用の作用（区間 chmax + 区間 max: ChmaxMax）
├── lis.rs           # 最長増加部分列（各位置で終わる LIS 長: lis_lengths / 1 本の復元（添字）: lis_indices。Reverse / (x, i) で包んで減少・広義にも使う）
├── math.rs          # Integer トレイト / 数列和（sum_of_arith・sum_of_range・sum_of_geom）/ mod 10^9+7（sum_of_arith_mod・sum_of_geom_mod・Comb: 戻り値は ac-library-rs の ModInt1000000007）/ 素数・約数（sieve・distinct_prime_factor_counts・factorize・divisors）/ 桁変換
├── pair.rs          # Pair<T>（成分ごとの加減算）
├── refops.rs        # 値渡しの演算子 impl から参照版（&T op U など）を生やすマクロ
├── seq.rs           # 部分列判定 / 辞書順最小の部分列（smallest_subsequence）/ 順列列挙 / 連長圧縮（run_length）
├── string.rs        # 回文判定など / 英小文字を 0..26 に写す（char_to_index）
├── subset.rs        # 部分集合の列挙（半分全列挙の下ごしらえ: subset_sums_by_count）
├── sumunionfind.rs  # 和の制約 x_a + x_b = c 用の符号付き Union-Find（SumUnionFind）
├── unionfind.rs     # Union-Find
└── wunionfind.rs    # 重み付き Union-Find（差 x_j - x_i = w）
```

## 解答の書き方

`main.rs` で、使いたい自作ライブラリを `atcoder_rust::<module>::<item>` で `use` する。

```rust
use atcoder_rust::unionfind::UnionFind;
use atcoder_rust::bsearch::{LowerBound, UpperBound};

#[fastout]
fn main() {
    input! { n: usize }
    let mut uf = UnionFind::new(n);
    // ...
}
```

外部 crate（`itertools` / `proconio` / `ndarray` / `pathfinding` など）はそのまま使える。これらは
AtCoder の判定環境にも存在するため、提出ファイルへは展開されない。

## 提出（1 ファイル化）

```sh
cargo run -q --bin bundle            # 提出コードを標準出力へ
cargo run -q --bin bundle | pbcopy   # そのままクリップボードへ
```

`main.rs` を解析し、使用している自作モジュールを（モジュール間の依存も辿って）
末尾に `mod <名> { .. }` として展開した 1 ファイルを出力する。出てきたものを
そのまま AtCoder に貼り付ければよい。`#[cfg(test)]` のテストは除去され、外部
crate の `use` はそのまま残る。

1 行目には出典としてこのリポジトリの URL がコメントで入る（提出コードから
ライブラリを辿れるようにするため）。変更する場合は `src/bin/bundle.rs` の
`BUNDLE_HEADER`。

## テスト

```sh
cargo test
```

各モジュール／`main.rs` の `#[cfg(test)]` テストはローカルで普通に実行できる
（提出ファイルには含まれない）。

## acc テンプレートとして使う

このリポジトリは [atcoder-cli (acc)](https://github.com/Tatamo/atcoder-cli) の
テンプレートとしてそのまま使える（`template.json` / `Makefile` 同梱）。

```sh
# acc の config-dir に配置
rsync -a --exclude target --exclude .git --exclude node_modules \
  ./ "$(acc config-dir)/atcoder-rust/"

# タスク生成（テンプレ指定）
acc new abc300 --template atcoder-rust
cd abc300/a   # src/main.rs を編集

# コンテスト作成後にタスクを個別追加する場合も同様
acc add a --template atcoder-rust
```

`acc add` / `acc new` で Rust を使うときは `--template atcoder-rust` を付ける。
毎回指定したくなければデフォルトテンプレートを切り替えておけば `--template` を
省略できる:

```sh
acc config default-template atcoder-rust
```

各タスクは独立した cargo プロジェクトになる。主な `make` ターゲット:

| コマンド | 動作 |
| --- | --- |
| `make test` | oj でサンプルテスト |
| `make bundle` | `submit.rs` を生成 |
| `make tb` | test → bundle |
| `make submit` | test → bundle → 提出（テスト失敗時は提出しない） |
| `make submit-force` | test 無しで bundle → 提出 |
| `make verify-bundle` | 提出ファイルが依存込みでコンパイルできるか検証 |
| `make clean` | `submit.rs` と `target` を削除 |

## 形式証明（Aeneas + Lean）

`main.rs` の `solve` を [Charon](https://github.com/AeneasVerif/charon) →
[Aeneas](https://github.com/AeneasVerif/aeneas) で Lean に翻訳し、`proof/` に書いた証明を検査できる。

```sh
make prove   # extract（翻訳）→ proof-init（依存の用意）→ lake build
```

| パス | 中身 |
| --- | --- |
| `proof/Solution.lean` | aeneas が生成する `solve` の Lean 版（名前空間 `atcoder_rust`）。手で編集しない |
| `proof/Proof/Spec.lean` | 証明を書く場所（書き方の例はファイル冒頭のコメント） |
| `proof/Proof/Util.lean` | 問題によらない補題（仕様から `solve n = ok v` を取り出す `eq_ok_of_spec`、具体値で評価するための `add_eval` / `push_eval` など） |
| `proof/Proof.lean` | `#print axioms` で、`sorry` や中身の無い axiom に頼っていないかを確認する |

- Charon / Aeneas は 環境変数 `AENEAS_ENV`（aeneas の flake のディレクトリ。`~/.zshenv` など公開しないファイルで設定する。未設定なら `make extract` などは止まる）の flake の devShell から使う。
  macOS では upstream の charon がテスト工程で落ちるので、その flake でテストを外している。
- Lean の依存（aeneas + Mathlib、約 7.6GB）は `LEAN_CACHE`（既定 `$(AENEAS_ENV)/lean/.lake/packages`）の
  ビルド済みのものを `cp -c`（APFS クローン）で各タスクに複製する。キャッシュが無ければ `lake update` で取得する。
- `proof/lakefile.lean` の aeneas のリビジョンは、`AENEAS_ENV` の `flake.lock` の aeneas と揃える。
- 抽出できる Rust の書き方: `solve` は `while` と添字アクセスで書く（イテレータ・クロージャ不可）。
  自作ライブラリ（別クレートの generic 関数）や `Vec::pop` は中身の無い axiom になるので使わない。
  借用先を直接 `match` せず、一度コピーしてから `match` する。
