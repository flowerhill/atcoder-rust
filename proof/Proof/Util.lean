/-
  問題によらず使える補題（abc435 A / D で使ったものを切り出したもの）。
-/
import Aeneas
open Aeneas Aeneas.Std Result

namespace Util

/-- 仕様 `m ⦃ x => x = v ⦄` から「実際に `ok v` になる」ことを取り出す。
    一般の仕様定理から、サンプルの具体値の定理を導くときに使う。 -/
theorem eq_ok_of_spec {α} {m : Result α} {v : α} (h : m ⦃ x => x = v ⦄) : m = ok v := by
  cases m <;> simp_all

/-! ### 具体的な入力での評価用（ループを `rw [loop.eq_1]` + `simp` で回すとき）

  生成コードのループは `loop`（`partial_fixpoint`）なので `rfl` / `decide` では計算できない。
  具体値で評価するときは
  ```
  unfold solve solve_loop0 ...           -- 外側のループ関数
  repeat (
    rw [loop.eq_1]                        -- 値の決まったループを 1 回だけ展開
    simp [solve_loop0.body, ...,          -- ループ本体（内側のループ関数も）
      Util.add_eval, Util.push_eval,
      alloc.vec.Vec.index_usize, alloc.vec.Vec.index_mut_usize, alloc.vec.Vec.set,
      Slice.index_usize, Slice.getElem?_Usize_eq, Usize.ofNatCore_val_eq])
  ```
  を回す（abc435 D の sample-1 はこれで通る）。
-/

/-- 小さい自然数は usize に収まる（`usize` は 32 bit か 64 bit）。 -/
theorem small_lt {k : Nat} (h : k < 1000) : k < 2 ^ UScalarTy.Usize.numBits := by
  have := System.Platform.numBits_eq
  simp only [UScalarTy.Usize_numBits_eq]
  rcases this with h' | h' <;> rw [h'] <;> omega

theorem small_le_max {k : Nat} (h : k < 1000) : k ≤ Usize.max := by
  have := small_lt h; scalar_tac

/-- オーバーフローしない usize の足し算は値どおりに成功する。 -/
theorem add_eval (x y : Usize) (h : x.val + y.val < 1000) :
    x + y = ok (Usize.ofNatCore (x.val + y.val) (small_lt h)) := by
  have := UScalar.add_equiv x y
  have hb := small_lt h
  simp only [UScalarTy.Usize_numBits_eq] at hb
  split at this
  · rename_i z hz
    rw [Result.match.isOk.mp hz]; congr 1
    apply UScalar.eq_of_val_eq
    rw [this.2.1, Usize.ofNatCore_val_eq]
  all_goals simp_all

/-- 短い Vec への push は末尾に足すだけ。 -/
theorem push_eval {α} (l : List α) (h) (x : α) (hs : l.length + 1 < 1000) :
    (alloc.vec.Vec.from l h).push x =
      ok (alloc.vec.Vec.from (l ++ [x]) (by simpa using small_le_max hs)) := by
  have := small_le_max hs
  unfold alloc.vec.Vec.push
  simp only [alloc.vec.Vec.from_val, List.concat_eq_append]
  rw [dite_eq_left_of_eq_true (by simp_all)]

end Util
