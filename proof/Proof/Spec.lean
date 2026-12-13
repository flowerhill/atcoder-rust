/-
  main.rs の `solve` についての証明を書く場所。

  `make prove` で solve を Lean に翻訳し（Solution.lean、名前空間 `atcoder_rust`）、
  このファイルを含む証明を検査する。生成コードは `cat proof/Solution.lean` で見られる。

  抽出できる Rust を書くコツ:
  - `solve` はイテレータ・クロージャを使わず `while` と添字アクセスで書く
  - 自作ライブラリ（別クレートの generic 関数）や `Vec::pop` などは中身の無い axiom になる
  - 借用先を直接 `match` せず、一度ローカルにコピーしてから `match` する

  書き方の例（abc435 A: 1 + … + n を返すループ）:
  ```
  theorem solve_loop_spec (n sum i : U64) ... :
      solve_loop n sum i ⦃ r => 2 * r.val = n.val * (n.val + 1) ⦄ := by
    unfold solve_loop
    apply loop.spec_decr_nat
      (measure := fun (p : U64 × U64) => n.val + 1 - p.2.val)   -- 停止の measure
      (inv := fun (p : U64 × U64) => ...)                         -- ループ不変条件
    · rintro ⟨s, j⟩ ⟨...⟩
      simp only [solve_loop.body]
      split
      · step*            -- 足し算などを spec 補題で 1 つずつ進める（オーバーフロー条件も出る）
        ...
      · ...
    · ...                -- 初期状態で不変条件が成り立つ
  ```
  サンプルの具体値は、一般の定理から `Util.eq_ok_of_spec` で導くのが楽。
-/
import Solution
import Proof.Util
open Aeneas Aeneas.Std Result ControlFlow atcoder_rust

-- 例: theorem solve_sample1 : solve 5#u64 = ok 15#u64 := ...
