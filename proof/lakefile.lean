import Lake
open Lake DSL

-- AENEAS_ENV（aeneas の flake のディレクトリ）の flake.lock にある aeneas と同じリビジョンに揃えること
-- （aeneas が生成する Lean コードとライブラリの版がずれると壊れる）
require aeneas from git
  "https://github.com/AeneasVerif/aeneas.git" @ "e62dd83d133d9043e7d3628096838b7430f36565" / "backends/lean"

package «solution» where

-- Solution.lean は aeneas が main.rs の solve から生成する（make extract）。手で編集しない。
@[default_target] lean_lib «Solution» {}
-- 証明はここ（Proof.lean と Proof/*.lean）に書く
@[default_target] lean_lib «Proof» {}
