//! 探索の「状態の集まり」を表すトレイト `StateSpace`。
//!
//! `BfsTree` などは状態ごとの記録（訪問済み・親・距離）を配列で持つ。そのために
//! 「状態は全部で何個あるか（`len`）」と「各状態を配列の何番目に置くか（`index`）」
//! を知る必要があり、それをこのトレイトで受け取る。
//!
//! 用意してある状態空間:
//! - `usize`: 頂点 0..n のグラフ。`BfsTree::new(n)` と書ける。
//! - `dir4::GridDirStates`: グリッドの (行, 列, 直前の向き)。

/// 状態の集まり。状態の型と、状態を 0..len の位置に対応させる方法を決める。
pub trait StateSpace {
    /// 状態の型（`usize`、`(r, c, Dir4)` など）。
    type State: Copy + PartialEq;

    /// 状態の総数。
    fn len(&self) -> usize;

    /// 状態が 1 つも無いか。
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 状態 s を置く配列の位置（0..len）。状態ごとに異なる位置を返すこと。
    fn index(&self, s: Self::State) -> usize;
}

/// 頂点 0..n のグラフ。状態 = 頂点番号そのもの。
///
/// ```
/// use atcoder_rust::state_space::StateSpace;
///
/// assert_eq!(5usize.len(), 5);
/// assert_eq!(5usize.index(3), 3);
/// ```
impl StateSpace for usize {
    type State = usize;

    fn len(&self) -> usize {
        *self
    }

    fn index(&self, v: usize) -> usize {
        debug_assert!(
            v < *self,
            "StateSpace for usize: 範囲外の頂点 v = {v}, 頂点数 = {self}"
        );
        v
    }
}
