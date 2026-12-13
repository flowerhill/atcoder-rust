//! 探索の「状態の集まり」を表すトレイト `StateSpace`。
//!
//! `BfsTree` などは状態ごとの記録（訪問済み・親・距離）を配列で持つ。そのために
//! 「状態は全部で何個あるか（`len`）」と「各状態を配列の何番目に置くか（`index`）」
//! を知る必要があり、それをこのトレイトで受け取る。
//!
//! 用意してある状態空間:
//! - `usize`: 頂点 0..n のグラフ。`BfsTree::new(n)` と書ける。
//! - `GridStates`: グリッドのマス (行, 列)。`BfsTree::on_grid(h, w)` と書ける。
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

/// グリッド h 行 × w 列のマス。状態 = (行, 列)。
///
/// 状態を (r, c) のまま扱えるので、探索のたびに通し番号 r * w + c と
/// 行き来しなくてよい。向きも状態に含めるなら `dir4::GridDirStates`。
///
/// ```
/// use atcoder_rust::state_space::{GridStates, StateSpace};
///
/// let space = GridStates::new(2, 3);
/// assert_eq!(space.len(), 6);
/// // 行優先: (0, 2) の次が (1, 0)
/// assert_eq!(space.index((0, 2)), 2);
/// assert_eq!(space.index((1, 0)), 3);
/// ```
pub struct GridStates {
    h: usize,
    w: usize,
}

impl GridStates {
    pub fn new(h: usize, w: usize) -> Self {
        Self { h, w }
    }
}

impl StateSpace for GridStates {
    type State = (usize, usize);

    /// 状態の総数 h * w。
    fn len(&self) -> usize {
        self.h * self.w
    }

    /// 行優先の通し番号 r * w + c。
    fn index(&self, (r, c): (usize, usize)) -> usize {
        debug_assert!(
            r < self.h && c < self.w,
            "GridStates::index: 盤外のマス (r, c) = ({r}, {c}), 盤面 = {}x{}",
            self.h,
            self.w
        );
        r * self.w + c
    }
}
