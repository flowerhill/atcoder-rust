//! グリッド(2 次元盤面)用ユーティリティ。入力の `Vec<Vec<T>>` をそのまま扱う。
//!
//! 盤面の (r, c) 添字・近傍列挙・回転などは pathfinding の `Matrix` を使う
//! （`Matrix::from_rows`・`neighbours`・`transposed` など）。

/// 盤面で値 x が最初に現れるマス (r, c)（行優先）。無ければ None。
/// 迷路の S / G のような、1 つだけ置かれた目印を探すときに使う。
///
/// ```
/// use atcoder_rust::grid::find_cell;
///
/// let s = vec![b"#S.".to_vec(), b"..G".to_vec()];
/// assert_eq!(find_cell(&s, &b'S'), Some((0, 1)));
/// assert_eq!(find_cell(&s, &b'G'), Some((1, 2)));
/// assert_eq!(find_cell(&s, &b'T'), None);
/// ```
pub fn find_cell<T: PartialEq>(grid: &[Vec<T>], x: &T) -> Option<(usize, usize)> {
    grid.iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|y| y == x).map(|c| (r, c)))
}

/// 2 次元配列の行と列を入れ替える。元の `a[y][x]` が戻り値の `[x][y]` になる。
///
/// 「列ごとの処理」を「行ごとの処理」に読み替えたいときに使う。要素は move するので
/// `T: Clone` を要求しない代わりに元の配列を消費する（両方要るなら `transpose(a.clone())`）。
/// なお列の集計だけが目的なら、転置を作らず 1 行ずつ足し込むほうが速くメモリも食わない。
///
/// 行の長さが揃っていない入力は panic する（短いほうに黙って切り詰めない）。
///
/// ```
/// use atcoder_rust::grid::transpose;
///
/// // 2x3 → 3x2
/// assert_eq!(
///     transpose(vec![vec![1, 2, 3], vec![4, 5, 6]]),
///     vec![vec![1, 4], vec![2, 5], vec![3, 6]]
/// );
///
/// // 文字グリッドを列ごとに見る
/// assert_eq!(
///     transpose(vec![vec!['a', 'b'], vec!['c', 'd']]),
///     vec![vec!['a', 'c'], vec!['b', 'd']]
/// );
///
/// assert!(transpose::<i32>(vec![]).is_empty());
/// ```
pub fn transpose<T>(a: Vec<Vec<T>>) -> Vec<Vec<T>> {
    let (h, w) = (a.len(), a.first().map_or(0, Vec::len));
    a.into_iter().fold(
        (0..w).map(|_| Vec::with_capacity(h)).collect::<Vec<_>>(),
        |mut cols, row| {
            assert_eq!(
                row.len(),
                w,
                "transpose: 行の長さが揃っていない (先頭行の長さ = {w}, 行数 = {h})"
            );
            cols.iter_mut().zip(row).for_each(|(col, x)| col.push(x));
            cols
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(vec![], vec![])] // 空
    #[case(vec![vec![1, 2, 3]], vec![vec![1], vec![2], vec![3]])] // 1xN → Nx1
    #[case(vec![vec![1], vec![2], vec![3]], vec![vec![1, 2, 3]])] // Nx1 → 1xN
    #[case(vec![vec![1, 2], vec![3, 4]], vec![vec![1, 3], vec![2, 4]])] // 正方
    #[case(vec![vec![1, 2, 3], vec![4, 5, 6]], vec![vec![1, 4], vec![2, 5], vec![3, 6]])] // 非正方（h と w の取り違え検出）
    #[case(vec![vec![], vec![], vec![]], vec![])] // 幅 0 の行だけ → 0 行
    fn transpose_cases(#[case] a: Vec<Vec<i32>>, #[case] expected: Vec<Vec<i32>>) {
        assert_eq!(transpose(a), expected);
    }

    #[test]
    fn transpose_twice_is_identity() {
        let a = vec![vec![1, 2, 3], vec![4, 5, 6]];
        assert_eq!(transpose(transpose(a.clone())), a);
    }

    #[test]
    fn transpose_moves_non_clone_values() {
        // Clone を要求しないので、Copy でない値もそのまま移せる
        let a = vec![vec!["a".to_string(), "b".to_string()]];
        assert_eq!(
            transpose(a),
            vec![vec!["a".to_string()], vec!["b".to_string()]]
        );
    }

    #[test]
    #[should_panic(expected = "transpose")]
    fn transpose_rejects_jagged() {
        transpose(vec![vec![1, 2], vec![3]]);
    }
}
