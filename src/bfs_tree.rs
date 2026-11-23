//! 経路復元つき BFS の部品（キュー + 訪問済み + 親 + 距離）。
//!
//! 探索ループそのものは呼び出し側で `while let Some(u) = tree.pop_next()` と書く。
//! このモジュールが受け持つのは、ループの外に出しても読みやすさを損なわない
//! 記録係の仕事（訪問済みチェック・親と距離の記録・経路復元）だけ。
//!
//! 頂点は任意の `Copy` な状態型 `S`（`usize`、`(r, c)`、`(r, c, Dir4)` など）。
//! 生成時に「状態 → 0..n の番号」の関数 `id` を渡すと、内部の配列はその番号で引く。
//! 呼び出し側は番号を意識せず、状態のまま push / pop / 経路復元できる。

use std::collections::VecDeque;

/// BFS のキューと、探索で得られる BFS 木（各状態の親と距離）。
///
/// ```
/// use atcoder_rust::bfs_tree::BfsTree;
///
/// // 頂点が usize のグラフ: 0 - 1 - 2 - 3 の一本道と、孤立点 4
/// let g = vec![vec![1], vec![0, 2], vec![1, 3], vec![2], vec![]];
/// let mut tree = BfsTree::new(5, |v: usize| v);
/// tree.push_start(0);
/// while let Some(u) = tree.pop_next() {
///     for &v in &g[u] {
///         tree.visit_from(u, v);
///     }
/// }
/// assert_eq!(tree.dist_from_start(3), Some(3));
/// assert_eq!(tree.dist_from_start(4), None);
/// assert_eq!(tree.restore_path_to(3), vec![0, 1, 2, 3]);
/// ```
///
/// 状態がグリッドのマス (r, c) のとき:
///
/// ```
/// use atcoder_rust::bfs_tree::BfsTree;
///
/// let (h, w) = (2, 2);
/// let mut tree = BfsTree::new(h * w, |(r, c): (usize, usize)| r * w + c);
/// tree.push_start((0, 0));
/// let u = tree.pop_next().unwrap();
/// tree.visit_from(u, (0, 1));
/// tree.visit_from((0, 1), (1, 1));
/// assert_eq!(tree.restore_path_to((1, 1)), vec![(0, 0), (0, 1), (1, 1)]);
/// ```
pub struct BfsTree<S, F> {
    id: F,
    queue: VecDeque<S>,
    /// 未訪問なら None。始点は自分自身を親に持つ。
    parent: Vec<Option<S>>,
    dist: Vec<usize>,
}

impl<S: Copy + PartialEq, F: Fn(S) -> usize> BfsTree<S, F> {
    /// 状態数 n と、状態を 0..n の番号にする関数 `id` で用意する（まだ始点は無い）。
    pub fn new(n: usize, id: F) -> Self {
        Self {
            id,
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
    /// let mut tree = BfsTree::new(3, |v: usize| v);
    /// assert!(tree.push_start(0));
    /// assert!(!tree.push_start(0));
    /// assert!(tree.push_start(2));
    /// assert_eq!(tree.restore_path_to(2), vec![2]);
    /// ```
    pub fn push_start(&mut self, v: S) -> bool {
        let i = (self.id)(v);
        if self.parent[i].is_some() {
            return false;
        }
        self.parent[i] = Some(v);
        self.dist[i] = 0;
        self.queue.push_back(v);
        true
    }

    /// 次に処理する状態をキューから取り出す。
    pub fn pop_next(&mut self) -> Option<S> {
        self.queue.pop_front()
    }

    /// u から v へ辺を辿る。v が未訪問なら親 u・距離 dist(u)+1 を記録してキューに積み true。
    /// 訪問済みなら何もせず false。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let mut tree = BfsTree::new(3, |v: usize| v);
    /// tree.push_start(0);
    /// let u = tree.pop_next().unwrap();
    /// assert!(tree.visit_from(u, 1));
    /// assert!(!tree.visit_from(u, 1)); // 2 回目は訪問済み
    /// assert!(!tree.visit_from(u, 0)); // 始点も訪問済み
    /// assert_eq!(tree.dist_from_start(1), Some(1));
    /// ```
    pub fn visit_from(&mut self, u: S, v: S) -> bool {
        let (iu, iv) = ((self.id)(u), (self.id)(v));
        debug_assert!(
            self.parent[iu].is_some(),
            "BfsTree::visit_from: 辿り元 (番号 {iu}) が未訪問 (行き先の番号 {iv})"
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
    pub fn dist_from_start(&self, v: S) -> Option<usize> {
        let i = (self.id)(v);
        self.parent[i].map(|_| self.dist[i])
    }

    /// BFS 木での v の親（1 つ手前の状態）。始点なら自分自身、未到達なら None。
    ///
    /// ```
    /// use atcoder_rust::bfs_tree::BfsTree;
    ///
    /// let mut tree = BfsTree::new(3, |v: usize| v);
    /// tree.push_start(0);
    /// tree.visit_from(0, 1);
    /// assert_eq!(tree.parent_of(0), Some(0));
    /// assert_eq!(tree.parent_of(1), Some(0));
    /// assert_eq!(tree.parent_of(2), None);
    /// ```
    pub fn parent_of(&self, v: S) -> Option<S> {
        self.parent[(self.id)(v)]
    }

    /// 始点から v までの最短経路の状態列（両端を含む）。v が未到達なら panic。
    pub fn restore_path_to(&self, v: S) -> Vec<S> {
        let mut path = vec![v];
        let mut cur = v;
        loop {
            let p = self.parent_of(cur).unwrap_or_else(|| {
                panic!(
                    "BfsTree::restore_path_to: 未到達の状態 (番号 {})",
                    (self.id)(v)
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
}
