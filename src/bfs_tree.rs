//! 経路復元つき BFS。
//!
//! 使い方は 2 通り:
//! - 丸ごと任せる: `find_path`（始点からゴールまでの最短経路）/ `explore`（到達できる全状態の距離）。
//!   呼び出し側は「始点」「ゴール判定」「ある状態から 1 歩で行ける状態」だけを渡す。
//! - 部品として使う: `push_start` / `pop_next` / `visit_from_to` / `restore_path_to` で
//!   ループを自分で書く（取り出し時に特別な処理が要るときなど）。
//!
//! 何を状態にするかは、生成時に渡す状態空間（`StateSpace`）で決まる:
//! - `BfsTree::new(n)`: 頂点 0..n のグラフ
//! - `BfsTree::on_grid(h, w)`: グリッドのマス (行, 列)
//! - `BfsTree::on_grid_with_dir(h, w)`: グリッドの (行, 列, 直前の向き)

use crate::state_space::{GridStates, StateSpace};
use std::collections::VecDeque;

/// BFS のキューと、探索で得られる BFS 木（各状態の親と距離）。
///
/// ```
/// use atcoder_rust::bfs_tree::BfsTree;
///
/// // 0 - 1 - 2 - 3 の一本道と、孤立点 4
/// let g = vec![vec![1], vec![0, 2], vec![1, 3], vec![2], vec![]];
/// let mut tree = BfsTree::new(5);
/// tree.push_start(0);
/// while let Some(u) = tree.pop_next() {
///     for &v in &g[u] {
///         tree.visit_from_to(u, v);
///     }
/// }
/// assert_eq!(tree.dist_from_start(3), Some(3));
/// assert_eq!(tree.dist_from_start(4), None);
/// assert_eq!(tree.restore_path_to(3), vec![0, 1, 2, 3]);
/// ```
pub struct BfsTree<Sp: StateSpace> {
    space: Sp,
    queue: VecDeque<Sp::State>,
    /// 未訪問なら None。始点は自分自身を親に持つ。
    parent: Vec<Option<Sp::State>>,
    dist: Vec<usize>,
}

impl<Sp: StateSpace> BfsTree<Sp> {
    /// 状態空間 `space` 上の BFS を用意する（まだ始点は無い）。
    pub fn new(space: Sp) -> Self {
        let n = space.len();
        Self {
            space,
            queue: VecDeque::new(),
            parent: vec![None; n],
            dist: vec![0; n],
        }
    }

    /// 始点 v を距離 0 で追加する。複数回呼べば多始点 BFS になる。
    /// 既に訪問済みなら何もせず false。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let mut tree = BfsTree::new(3);
    /// assert!(tree.push_start(0));
    /// assert!(!tree.push_start(0));
    /// assert!(tree.push_start(2));
    /// assert_eq!(tree.restore_path_to(2), vec![2]);
    /// ```
    pub fn push_start(&mut self, v: Sp::State) -> bool {
        let i = self.space.index(v);
        if self.parent[i].is_some() {
            return false;
        }
        self.parent[i] = Some(v);
        self.dist[i] = 0;
        self.queue.push_back(v);
        true
    }

    /// 次に処理する状態をキューから取り出す。
    pub fn pop_next(&mut self) -> Option<Sp::State> {
        self.queue.pop_front()
    }

    /// u から v へ辺を辿る。v が未訪問なら親 u・距離 dist(u)+1 を記録してキューに積み true。
    /// 訪問済みなら何もせず false。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let mut tree = BfsTree::new(3);
    /// tree.push_start(0);
    /// let u = tree.pop_next().unwrap();
    /// assert!(tree.visit_from_to(u, 1));
    /// assert!(!tree.visit_from_to(u, 1)); // 2 回目は訪問済み
    /// assert!(!tree.visit_from_to(u, 0)); // 始点も訪問済み
    /// assert_eq!(tree.dist_from_start(1), Some(1));
    /// ```
    pub fn visit_from_to(&mut self, u: Sp::State, v: Sp::State) -> bool {
        let (iu, iv) = (self.space.index(u), self.space.index(v));
        debug_assert!(
            self.parent[iu].is_some(),
            "BfsTree::visit_from_to: 辿り元 (位置 {iu}) が未訪問 (行き先の位置 {iv})"
        );
        if self.parent[iv].is_some() {
            return false;
        }
        self.parent[iv] = Some(u);
        self.dist[iv] = self.dist[iu] + 1;
        self.queue.push_back(v);
        true
    }

    /// 始点からの距離。未到達なら None。
    pub fn dist_from_start(&self, v: Sp::State) -> Option<usize> {
        let i = self.space.index(v);
        self.parent[i].map(|_| self.dist[i])
    }

    /// BFS 木での v の親（1 つ手前の状態）。始点なら自分自身、未到達なら None。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let mut tree = BfsTree::new(3);
    /// tree.push_start(0);
    /// tree.visit_from_to(0, 1);
    /// assert_eq!(tree.parent_of(0), Some(0));
    /// assert_eq!(tree.parent_of(1), Some(0));
    /// assert_eq!(tree.parent_of(2), None);
    /// ```
    pub fn parent_of(&self, v: Sp::State) -> Option<Sp::State> {
        self.parent[self.space.index(v)]
    }

    /// 始点から v までの最短経路の状態列（両端を含む）。v が未到達なら panic。
    pub fn restore_path_to(&self, v: Sp::State) -> Vec<Sp::State> {
        let mut path = vec![v];
        let mut cur = v;
        loop {
            let p = self.parent_of(cur).unwrap_or_else(|| {
                panic!(
                    "BfsTree::restore_path_to: 未到達の状態 (位置 {})",
                    self.space.index(v)
                )
            });
            if p == cur {
                break;
            }
            path.push(p);
            cur = p;
        }
        path.reverse();
        path
    }

    /// 始点 `starts` から BFS し、`is_goal` を満たす状態に最初に着いたら、
    /// 始点からそこまでの最短経路（状態列、両端を含む）を返す。着かなければ None。
    ///
    /// `next_states(u)` は、状態 u から 1 歩で行ける状態を返す（訪問済みかどうかは気にしなくてよい）。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// // 0 - 1 - 2 - 3 の一本道と、孤立点 4
    /// let g = vec![vec![1], vec![0, 2], vec![1, 3], vec![2], vec![]];
    /// let path = BfsTree::new(5).find_path([0], |v| v == 3, |u| g[u].clone());
    /// assert_eq!(path, Some(vec![0, 1, 2, 3]));
    /// let none = BfsTree::new(5).find_path([0], |v| v == 4, |u| g[u].clone());
    /// assert_eq!(none, None);
    /// ```
    pub fn find_path<I>(
        mut self,
        starts: impl IntoIterator<Item = Sp::State>,
        mut is_goal: impl FnMut(Sp::State) -> bool,
        mut next_states: impl FnMut(Sp::State) -> I,
    ) -> Option<Vec<Sp::State>>
    where
        I: IntoIterator<Item = Sp::State>,
    {
        for s in starts {
            self.push_start(s);
        }
        while let Some(u) = self.pop_next() {
            if is_goal(u) {
                return Some(self.restore_path_to(u));
            }
            for v in next_states(u) {
                self.visit_from_to(u, v);
            }
        }
        None
    }

    /// 始点 `starts` から到達できる状態をすべて BFS で調べる。
    /// 終わった後は `dist_from_start` / `restore_path_to` で結果を引ける。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let g = vec![vec![1], vec![0, 2], vec![1, 3], vec![2], vec![]];
    /// let tree = BfsTree::new(5).explore([0], |u| g[u].clone());
    /// assert_eq!(tree.dist_from_start(3), Some(3));
    /// assert_eq!(tree.dist_from_start(4), None);
    /// ```
    pub fn explore<I>(
        mut self,
        starts: impl IntoIterator<Item = Sp::State>,
        mut next_states: impl FnMut(Sp::State) -> I,
    ) -> Self
    where
        I: IntoIterator<Item = Sp::State>,
    {
        for s in starts {
            self.push_start(s);
        }
        while let Some(u) = self.pop_next() {
            for v in next_states(u) {
                self.visit_from_to(u, v);
            }
        }
        self
    }
}

impl BfsTree<GridStates> {
    /// グリッド h 行 × w 列のマス (行, 列) を状態にした BFS。
    /// `BfsTree::new(GridStates::new(h, w))` の近道。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// // 3x3 の盤面で (0, 1) から (2, 2) へ。状態は (r, c) のまま扱える
    /// let s = ["#.#", "...", ".#."].map(|r| r.chars().collect::<Vec<_>>());
    /// let next = |(r, c): (usize, usize)| {
    ///     [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)]
    ///         .into_iter()
    ///         .filter(|&(nr, nc)| nr < 3 && nc < 3 && s[nr][nc] != '#')
    ///         .collect::<Vec<_>>()
    /// };
    /// let path = BfsTree::on_grid(3, 3).find_path([(0, 1)], |p| p == (2, 2), next);
    /// assert_eq!(path, Some(vec![(0, 1), (1, 1), (1, 2), (2, 2)]));
    /// ```
    pub fn on_grid(h: usize, w: usize) -> Self {
        BfsTree::new(GridStates::new(h, w))
    }
}
