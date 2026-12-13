use crate::cmp::chmin;

/// 無向辺のリストから n 頂点の隣接リストを作る(0-indexed)。各辺を両方向に張る。
///
/// ```
/// use atcoder_rust::graph::build_undirected_graph;
/// let g = build_undirected_graph(3, &[(0, 1), (1, 2)]);
/// assert_eq!(g, vec![vec![1], vec![0, 2], vec![1]]);
/// ```
pub fn build_undirected_graph(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut g = vec![vec![]; n];
    for &(a, b) in edges {
        g[a].push(b);
        g[b].push(a);
    }
    g
}

/// 有向辺 a → b のリストから n 頂点の隣接リストを作る(0-indexed)。辺は a → b の向きだけに張る。
///
/// 逆辺グラフが欲しいときは、辺を (b, a) に入れ替えて渡す。
///
/// ```
/// use atcoder_rust::graph::build_directed_graph;
/// use itertools::Itertools;
///
/// let edges = [(0, 1), (1, 2), (0, 2)];
/// assert_eq!(build_directed_graph(3, &edges), vec![vec![1, 2], vec![2], vec![]]);
///
/// // 逆辺グラフ: 辺を入れ替えて渡す
/// let rev_edges = edges.iter().map(|&(a, b)| (b, a)).collect_vec();
/// assert_eq!(build_directed_graph(3, &rev_edges), vec![vec![], vec![0], vec![1, 0]]);
/// ```
pub fn build_directed_graph(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut g = vec![vec![]; n];
    for &(a, b) in edges {
        g[a].push(b);
    }
    g
}

/// 重み付き無向辺のリストから n 頂点の隣接リストを作る(0-indexed)。各辺を両方向に張る。
///
/// ```
/// use atcoder_rust::graph::build_undirected_weighted_graph;
/// let g = build_undirected_weighted_graph(3, &[(0, 1, 5), (1, 2, 7)]);
/// assert_eq!(g, vec![vec![(1, 5)], vec![(0, 5), (2, 7)], vec![(1, 7)]]);
/// ```
pub fn build_undirected_weighted_graph<W: Copy>(
    n: usize,
    edges: &[(usize, usize, W)],
) -> Vec<Vec<(usize, W)>> {
    let mut g = vec![vec![]; n];
    for &(a, b, w) in edges {
        g[a].push((b, w));
        g[b].push((a, w));
    }
    g
}

/// 木 `g`(隣接リスト)を `root` から辿り、行きがけ順 `order` と親配列 `parent` を返す。
/// `order` 上で親は必ず子より前に並ぶので、逆順に走査すれば帰りがけ順の木 DP ができる。
/// `root` の親は `usize::MAX`。再帰を使わないので深い木でもスタックオーバーフローしない。
/// `g` は木(連結・閉路なし)であること。
///
/// ```
/// use atcoder_rust::graph::tree_order;
/// // 木: 0-1, 1-2, 0-3
/// let g = vec![vec![1, 3], vec![0, 2], vec![1], vec![0]];
/// let (order, parent) = tree_order(&g, 0);
/// assert_eq!(order[0], 0);
/// assert_eq!(parent, vec![usize::MAX, 0, 1, 0]);
/// ```
pub fn tree_order(g: &[Vec<usize>], root: usize) -> (Vec<usize>, Vec<usize>) {
    let n = g.len();
    let mut order = Vec::with_capacity(n);
    let mut parent = vec![usize::MAX; n];
    let mut stack = vec![root];
    while let Some(v) = stack.pop() {
        order.push(v);
        for &u in &g[v] {
            if u != parent[v] {
                parent[u] = v;
                stack.push(u);
            }
        }
    }
    (order, parent)
}

/// 木 `g` を `root` に根付けたときの、各頂点の部分木サイズを返す。O(N)。
/// `size[root]` は全頂点数になる。再帰を使わないので深い木でも安全。
///
/// ```
/// use atcoder_rust::graph::{build_undirected_graph, subtree_sizes};
/// // 木: 0-1, 1-2, 0-3
/// let g = build_undirected_graph(4, &[(0, 1), (1, 2), (0, 3)]);
/// assert_eq!(subtree_sizes(&g, 0), vec![4, 2, 1, 1]);
/// ```
pub fn subtree_sizes(g: &[Vec<usize>], root: usize) -> Vec<usize> {
    let (order, parent) = tree_order(g, root);

    // order は親が子より先に並ぶので、根以外を逆順に辿れば子から親へ積み上がる
    let mut size = vec![1; g.len()];
    for &v in order[1..].iter().rev() {
        size[parent[v]] += size[v];
    }
    size
}

/// 木 `g` を `root` に向かって帰りがけ順に畳み込む木 DP。全頂点の DP 値を返す。O(N)。
///
/// - `init(v)`: 頂点 `v` 単体(子を畳み込む前)の DP 値
/// - `merge(acc, v, child, u)`: `v` の現在値 `acc` に子 `u` の確定値 `child` を畳み込む
///
/// ```
/// use atcoder_rust::graph::tree_dp;
/// // 木: 0-1, 1-2, 0-3 の部分木サイズ
/// let g = vec![vec![1, 3], vec![0, 2], vec![1], vec![0]];
/// let size = tree_dp(&g, 0, |_| 1usize, |&acc, _, &child, _| acc + child);
/// assert_eq!(size, vec![4, 2, 1, 1]);
/// ```
pub fn tree_dp<T>(
    g: &[Vec<usize>],
    root: usize,
    init: impl FnMut(usize) -> T,
    mut merge: impl FnMut(&T, usize, &T, usize) -> T,
) -> Vec<T> {
    let (order, parent) = tree_order(g, root);
    let mut dp: Vec<T> = (0..g.len()).map(init).collect();
    for &v in order.iter().rev() {
        for &u in &g[v] {
            if u != parent[v] {
                dp[v] = merge(&dp[v], v, &dp[u], u);
            }
        }
    }
    dp
}

/// 木 `g` の直径(最も離れた 2 頂点間の辺数)と、その両端の頂点を返す。O(N)。
///
/// 適当な頂点から最遠の頂点 a を取り、a から最遠の頂点 b を取る（2 回の木の走査）。
/// `g` は木(連結・閉路なし)であること。
///
/// ```
/// use atcoder_rust::graph::{build_undirected_graph, tree_diameter};
/// // 木: 0-1, 1-2, 1-3 （直径は 2-1-3 などの 2 辺）
/// let g = build_undirected_graph(4, &[(0, 1), (1, 2), (1, 3)]);
/// let (d, _) = tree_diameter(&g);
/// assert_eq!(d, 2);
/// ```
pub fn tree_diameter(g: &[Vec<usize>]) -> (usize, (usize, usize)) {
    // start を根にした深さ（辺数）が最大の (深さ, 頂点)
    let farthest = |start: usize| -> (usize, usize) {
        let (order, parent) = tree_order(g, start);
        let mut depth = vec![0; g.len()];
        for &v in &order[1..] {
            depth[v] = depth[parent[v]] + 1;
        }
        order
            .into_iter()
            .map(|v| (depth[v], v))
            .max()
            .expect("tree_diameter: tree_order は根を必ず含む")
    };
    let (_, a) = farthest(0);
    let (d, b) = farthest(a);
    (d, (a, b))
}

/// 全点対間最短距離を隣接行列上で in-place に求める(ワーシャル・フロイド法、O(V^3))。
///
/// `d[i][j]` には辺 i→j のコスト(辺が無ければ `i64::MAX`、`d[i][i]` は 0)を入れておく。
/// 負辺があっても動くが、負閉路があると結果は不定。
///
/// ```
/// use atcoder_rust::graph::warshall_floyd;
/// // 0 -1- 1 -2- 2、0-2 に直通辺なし
/// let inf = i64::MAX;
/// let mut d = vec![vec![0, 1, inf], vec![1, 0, 2], vec![inf, 2, 0]];
/// warshall_floyd(&mut d);
/// assert_eq!(d[0][2], 3);
/// ```
pub fn warshall_floyd(d: &mut [Vec<i64>]) {
    let n = d.len();
    for k in 0..n {
        for i in 0..n {
            if d[i][k] == i64::MAX {
                continue;
            }
            for j in 0..n {
                if d[k][j] == i64::MAX {
                    continue;
                }
                let via = d[i][k] + d[k][j];
                chmin(&mut d[i][j], via);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 直径の端点が根 0 と一致しない木でも、2 回 BFS で正しく取れる
    #[test]
    fn tree_diameter_two_passes() {
        // 木: 0-1, 1-2, 2-3, 2-4 （直径は 0-1-2-3 の 3 辺）
        let g = build_undirected_graph(5, &[(0, 1), (1, 2), (2, 3), (2, 4)]);
        let (d, (a, b)) = tree_diameter(&g);
        assert_eq!(d, 3);
        // 直径は 0-1-2-3 と 0-1-2-4 の 2 通り
        let mut ends = [a, b];
        ends.sort();
        assert!(ends == [0, 3] || ends == [0, 4], "ends = {ends:?}");
    }

    #[test]
    fn tree_order_parents_before_children() {
        // 木: 0-1, 1-2, 0-3
        let g = build_undirected_graph(4, &[(0, 1), (1, 2), (0, 3)]);
        let (order, parent) = tree_order(&g, 0);
        assert_eq!(order.len(), 4);
        assert_eq!(order[0], 0);
        assert_eq!(parent, vec![usize::MAX, 0, 1, 0]);
        // order 上で親は子より前
        let pos: Vec<usize> = (0..4)
            .map(|v| order.iter().position(|&x| x == v).unwrap())
            .collect();
        for v in 1..4 {
            assert!(pos[parent[v]] < pos[v], "parent of {} must come first", v);
        }
    }

    #[test]
    fn subtree_sizes_rooted_at_0() {
        // 木: 0-1, 1-2, 0-3
        let g = build_undirected_graph(4, &[(0, 1), (1, 2), (0, 3)]);
        assert_eq!(subtree_sizes(&g, 0), vec![4, 2, 1, 1]);
    }

    // 深さ 2 以上の木でないと「部分木サイズ」と「1 + 子の数」が区別できない
    #[test]
    fn subtree_sizes_accumulates_grandchildren() {
        // 木: 0-1, 1-2, 2-3 のパス
        let g = build_undirected_graph(4, &[(0, 1), (1, 2), (2, 3)]);
        assert_eq!(subtree_sizes(&g, 0), vec![4, 3, 2, 1]);
    }

    // 根を変えるとサイズも変わる（根の部分木は常に全体）
    #[test]
    fn subtree_sizes_depends_on_root() {
        // 木: 0-1, 1-2, 0-3
        let g = build_undirected_graph(4, &[(0, 1), (1, 2), (0, 3)]);
        assert_eq!(subtree_sizes(&g, 2), vec![2, 3, 4, 1]);
    }

    #[test]
    fn subtree_sizes_deep_path_no_stack_overflow() {
        // 10^5 頂点のパスでも落ちない
        let n = 100_000;
        let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let g = build_undirected_graph(n, &edges);
        let size = subtree_sizes(&g, 0);
        assert_eq!(size[0], n);
        assert_eq!(size[n - 1], 1);
    }

    #[test]
    fn tree_dp_subtree_sizes() {
        // 木: 0-1, 1-2, 0-3
        let g = build_undirected_graph(4, &[(0, 1), (1, 2), (0, 3)]);
        let size = tree_dp(&g, 0, |_| 1usize, |&acc, _, &child, _| acc + child);
        assert_eq!(size, vec![4, 2, 1, 1]);
    }

    #[test]
    fn tree_dp_deep_path_no_stack_overflow() {
        // 10^5 頂点のパスでも落ちない
        let n = 100_000;
        let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let g = build_undirected_graph(n, &edges);
        let size = tree_dp(&g, 0, |_| 1usize, |&acc, _, &child, _| acc + child);
        assert_eq!(size[0], n);
    }

    // 直通辺より迂回のほうが安いケースと、到達不能(MAX)が残るケース
    #[test]
    fn warshall_floyd_shortest_paths() {
        let inf = i64::MAX;
        // 0-1(1), 1-2(2), 0-2(10) の無向グラフ + 孤立点 3
        let mut d = vec![
            vec![0, 1, 10, inf],
            vec![1, 0, 2, inf],
            vec![10, 2, 0, inf],
            vec![inf, inf, inf, 0],
        ];
        warshall_floyd(&mut d);
        assert_eq!(d[0][2], 3); // 直通 10 より 0->1->2 の 3
        assert_eq!(d[0][3], inf); // 到達不能はオーバーフローせず MAX のまま
    }
}
