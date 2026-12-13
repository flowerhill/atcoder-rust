# AtCoder Rust テンプレート用タスク Makefile
BIN := atcoder-rust

# --- 単体ターゲット ---

# ユニットテスト（main.rs の #[cfg(test)] mod tests + 自作ライブラリ）。
# doctest はライブラリ全体で数十秒かかるので、解答ループ用のこちらでは走らせない。
# 特定のケースだけ流すときは引数で絞る: make ut T=solve_cases
ut unit:
	cargo test -q --lib --bins $(if $(T),-- $(T))

# doctest 込みで全部走らせる（ライブラリ側に手を入れたとき用）
unit-all:
	cargo test -q

# oj でサンプルテスト（release ビルドした実行ファイルで実行）
test:
	cargo build -q --release --bin $(BIN)
	oj test -c "./target/release/$(BIN)" -d test

# 提出用の 1 ファイルを生成（main.rs が使う自作モジュールを束ねる）し、
# rustfmt で整形する（bundler は mod で包むだけでインデントしないため）
bundle:
	cargo run -q --bin bundle > submit.rs
	@rustfmt --edition 2021 submit.rs

# 提出用ファイルが（外部 crate 込みで）コンパイルできるか検証。
# 一時的に cargo の bin として置いて依存込みで cargo check する。
verify-bundle: bundle
	@cp submit.rs src/bin/_verify_submit.rs
	@cargo check -q --bin _verify_submit; st=$$?; rm -f src/bin/_verify_submit.rs; \
	  if [ $$st -eq 0 ]; then echo "verify-bundle: fmt & check OK"; else echo "verify-bundle: FAILED"; fi; exit $$st

# --- 連結ターゲット（make は前提を左から順に実行し、失敗で中断する）---

# テスト → バンドル
tb test-bundle: test bundle

# テスト → バンドル → acc で提出（テストが落ちたら提出しない）
submit: test bundle
	acc submit -- -y

# テスト無しでバンドル → 提出
submit-force: bundle
	acc submit -- -y

# --- 形式証明（Aeneas + Lean）---
# main.rs の solve を Charon → Aeneas で Lean に翻訳し、proof/ の証明を lake で検査する。
# Charon / Aeneas は AENEAS_ENV の flake の devShell から使う。
# 場所は公開しないファイル（~/.zshenv など）で環境変数 AENEAS_ENV に設定する。
# 未設定なら、形式証明のターゲットだけがメッセージを出して止まる。
# 依存パッケージ（aeneas + Mathlib, 約 7.6GB）の置き場。lakefile と同じ aeneas リビジョンで
# ビルド済みのものをタスクごとに APFS クローン（cp -c）するので、容量も時間もほぼかからない。
LEAN_CACHE ?= $(AENEAS_ENV)/lean/.lake/packages

# AENEAS_ENV が未設定なら止める（extract / proof-init の前提）
require-aeneas-env:
	@test -n "$(AENEAS_ENV)" || { echo "AENEAS_ENV が未設定です（aeneas の flake のディレクトリを ~/.zshenv などで設定する）"; exit 1; }

# solve を Lean に翻訳して proof/Solution.lean を作り直す
extract: require-aeneas-env
	nix develop $(AENEAS_ENV) --command bash -c '\
	  charon cargo --preset aeneas --start-from-if-exists "crate::solve" \
	    --dest-file proof/solution.llbc -- --bin $(BIN) && \
	  aeneas -backend lean -dest proof proof/solution.llbc'

# proof/.lake/packages が無ければ用意する（キャッシュがあればクローン、無ければ取得）
proof-init: require-aeneas-env
	@if [ ! -d proof/.lake/packages ]; then \
	  if [ -d "$(LEAN_CACHE)/mathlib" ]; then \
	    echo "proof-init: $(LEAN_CACHE) をクローン"; \
	    mkdir -p proof/.lake && cp -Rc "$(LEAN_CACHE)" proof/.lake/packages; \
	  else \
	    echo "proof-init: キャッシュが無いので取得する（初回は時間がかかる）"; \
	    cd proof && lake update && lake exe cache get; \
	  fi; \
	fi

# 翻訳し直してから Lean の証明（proof/Proof.lean, proof/Proof/*.lean）を検査する
prove: extract proof-init
	cd proof && lake build

# --- その他 ---

clean:
	rm -f submit.rs
	cargo clean

help:
	@echo "make ut            - ユニットテスト (cargo test, doctest 除く)  例: make ut T=solve_cases"
	@echo "make unit-all      - ユニットテスト + doctest"
	@echo "make test          - サンプルテスト (oj)"
	@echo "make bundle        - submit.rs を生成"
	@echo "make tb            - test → bundle"
	@echo "make submit        - test → bundle → 提出 (テスト失敗時は提出しない)"
	@echo "make submit-force  - test 無しで bundle → 提出"
	@echo "make verify-bundle - submit.rs を整形し単体でコンパイルできるか確認"
	@echo "make extract       - solve を Aeneas で Lean に翻訳 (proof/Solution.lean)"
	@echo "make proof-init    - proof/.lake/packages を用意 (キャッシュをクローン)"
	@echo "make prove         - extract → proof-init → Lean の証明を検査"
	@echo "make clean         - submit.rs と target を削除"

.PHONY: ut unit unit-all test bundle verify-bundle tb test-bundle submit submit-force extract proof-init prove clean help require-aeneas-env
