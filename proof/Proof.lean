import Proof.Spec

-- 証明が sorry や Aeneas のモデル化されていない関数（axiom）に頼っていないことの確認。
-- Lean 標準の propext / Classical.choice / Quot.sound だけが出てくれば OK。
-- 例: #print axioms solve_sample1
