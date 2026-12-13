//! 累積和（静的な列に対する区間和クエリ）。

use std::ops::{Add, Sub};

/// 列 `xs` の累積和を返す。返り値 `s` は長さ `xs.len() + 1` で `s[i] = xs[..i]` の総和。
/// 先頭に 0 が入る形なので、半開区間 `[l, r)` の和は `s[r] - s[l]`（`range_sum`）で取れる。
/// 構築 `O(n)`、以降のクエリ 1 回 `O(1)`。
///
/// ```
/// use atcoder_rust::cumsum::cumsum;
///
/// assert_eq!(cumsum([1u64, 2, 3, 4]), vec![0, 1, 3, 6, 10]);
///
/// // 空列でも先頭の 0 だけは入る
/// assert_eq!(cumsum(Vec::<i64>::new()), vec![0]);
///
/// // 負の値でもよい
/// assert_eq!(cumsum([3i64, -5, 2]), vec![0, 3, -2, 0]);
/// ```
pub fn cumsum<T>(xs: impl IntoIterator<Item = T>) -> Vec<T>
where
    T: Copy + Default + Add<Output = T>,
{
    std::iter::once(T::default())
        .chain(xs.into_iter().scan(T::default(), |acc, x| {
            *acc = *acc + x;
            Some(*acc)
        }))
        .collect()
}

/// `cumsum` が返した累積和 `s` から、半開区間 `[l, r)` の和を取り出す。`O(1)`。
///
/// 閉区間 `[l, r]` が欲しいときは `range_sum(s, l, r + 1)` と呼ぶ。
///
/// ```
/// use atcoder_rust::cumsum::{cumsum, range_sum};
///
/// let s = cumsum([1u64, 2, 3, 4]);
/// assert_eq!(range_sum(&s, 1, 3), 5); // 2 + 3
/// assert_eq!(range_sum(&s, 0, 4), 10); // 全体
/// assert_eq!(range_sum(&s, 2, 2), 0); // 空区間
/// ```
pub fn range_sum<T>(s: &[T], l: usize, r: usize) -> T
where
    T: Copy + Sub<Output = T>,
{
    s[r] - s[l]
}

/// 2 次元累積和: `h × w` のグリッドから、矩形和クエリ用の表を作る。`O(h * w)`。
///
/// 返り値 `s` は `(h + 1) × (w + 1)` で、`s[r][c] = 左上 (0, 0) から (r - 1, c - 1)
/// までの総和`。1 次元の [`cumsum`] と同じく先頭に 0 の行・列が入る形なので、
/// 矩形和は [`rect_sum`]（半開）/ [`rect_sum_inclusive`]（閉）で取り出す。
/// 構築 `O(h * w)`、以降のクエリ 1 回 `O(1)`。
///
/// 条件判定を 0/1 で載せたいだけなら、中間グリッドを作らずに済む
/// [`cumsum_2d_from_fn`] を使う。矩形への一括加算が目的なら
/// [`crate::imos::Imos2D`] のほうで、こちらはその読み出し側に当たる。
///
/// ```
/// use atcoder_rust::cumsum::{cumsum_2d, rect_sum, rect_sum_inclusive};
///
/// let grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
/// let s = cumsum_2d(2, 3, &grid);
///
/// assert_eq!(rect_sum(&s, (0, 0), (2, 3)), 21); // 全体
/// assert_eq!(rect_sum_inclusive(&s, (0, 1), (1, 2)), 16); // 2 + 3 + 5 + 6
/// assert_eq!(rect_sum(&s, (1, 1), (1, 3)), 0); // 高さ 0 の矩形は 0
/// ```
pub fn cumsum_2d<T>(h: usize, w: usize, grid: &[Vec<T>]) -> Vec<Vec<T>>
where
    T: Copy + Default + Add<Output = T> + Sub<Output = T>,
{
    debug_assert!(
        grid.len() == h && grid.iter().all(|row| row.len() == w),
        "cumsum_2d: グリッドの形が h × w と違う h = {}, w = {}, grid = {} 行, 先頭の行の長さ = {:?}",
        h,
        w,
        grid.len(),
        grid.first().map(Vec::len)
    );

    cumsum_2d_from_fn(h, w, |r, c| grid[r][c])
}

/// 各セルの値を `f(r, c)` で与える [`cumsum_2d`]。`O(h * w)`。
///
/// 「別のグリッドが条件を満たすか」を 0/1 で載せたいときに、中間グリッドを作らずに済む。
///
/// ```
/// use atcoder_rust::cumsum::{cumsum_2d_from_fn, rect_sum, rect_sum_inclusive};
///
/// let grid = vec![vec!['#', '.', '#'], vec!['.', '#', '#']];
/// let s = cumsum_2d_from_fn(2, 3, |r, c| (grid[r][c] == '#') as u32);
///
/// assert_eq!(rect_sum(&s, (0, 0), (2, 3)), 4); // 盤面全体の '#' の個数
/// assert_eq!(rect_sum_inclusive(&s, (1, 1), (1, 2)), 2); // 下の行の右 2 マス
/// ```
pub fn cumsum_2d_from_fn<T>(h: usize, w: usize, f: impl Fn(usize, usize) -> T) -> Vec<Vec<T>>
where
    T: Copy + Default + Add<Output = T> + Sub<Output = T>,
{
    let mut s = vec![vec![T::default(); w + 1]; h + 1];
    for r in 0..h {
        for c in 0..w {
            // 足す項をまとめてから引く（符号なし型でも途中で桁借りしない）
            s[r + 1][c + 1] = (s[r][c + 1] + s[r + 1][c] + f(r, c)) - s[r][c];
        }
    }

    s
}

/// `cumsum_2d` が返した表 `s` から、半開矩形 `[r1, r2) × [c1, c2)` の和を取り出す。`O(1)`。
///
/// 閉矩形が欲しいときは [`rect_sum_inclusive`] を使う。
/// `r1 == r2` や `c1 == c2`（高さ・幅 0）は和 0 になる。
///
/// ```
/// use atcoder_rust::cumsum::{cumsum_2d, rect_sum};
///
/// let s = cumsum_2d(2, 2, &[vec![1i64, 2], vec![3, 4]]);
/// assert_eq!(rect_sum(&s, (0, 0), (1, 2)), 3); // 上の行
/// assert_eq!(rect_sum(&s, (0, 1), (2, 2)), 6); // 右の列
/// ```
pub fn rect_sum<T>(s: &[Vec<T>], (r1, c1): (usize, usize), (r2, c2): (usize, usize)) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T>,
{
    debug_assert!(
        r1 <= r2 && r2 < s.len() && c1 <= c2 && c2 < s[0].len(),
        "rect_sum: 矩形が範囲外 (r1, c1) = {:?}, (r2, c2) = {:?}, h = {}, w = {}",
        (r1, c1),
        (r2, c2),
        s.len() - 1,
        s[0].len() - 1
    );

    // 足す項をまとめてから引く（符号なし型でも途中で桁借りしない）
    (s[r2][c2] + s[r1][c1]) - (s[r1][c2] + s[r2][c1])
}

/// `cumsum_2d` が返した表 `s` から、閉矩形 `[r1, r2] × [c1, c2]` の和を取り出す。`O(1)`。
///
/// `rect_sum(s, (r1, c1), (r2 + 1, c2 + 1))` と同じ。入力が閉区間で与えられる問題で、
/// 呼び出し側に `+ 1` を書かずに済ませるためのもの。
///
/// ```
/// use atcoder_rust::cumsum::{cumsum_2d, rect_sum_inclusive};
///
/// let s = cumsum_2d(3, 3, &[vec![1u64, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
/// assert_eq!(rect_sum_inclusive(&s, (1, 0), (2, 1)), 4 + 5 + 7 + 8);
/// assert_eq!(rect_sum_inclusive(&s, (2, 2), (2, 2)), 9); // 1 マスだけ
/// ```
pub fn rect_sum_inclusive<T>(s: &[Vec<T>], (r1, c1): (usize, usize), (r2, c2): (usize, usize)) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T>,
{
    rect_sum(s, (r1, c1), (r2 + 1, c2 + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(vec![], vec![0])] // 空列
    #[case(vec![7], vec![0, 7])] // 1 要素
    #[case(vec![0, 0, 0], vec![0, 0, 0, 0])] // 全部 0
    #[case(vec![1, 2, 3, 4], vec![0, 1, 3, 6, 10])] // 典型
    fn cumsum_cases(#[case] xs: Vec<u64>, #[case] expected: Vec<u64>) {
        assert_eq!(cumsum(xs), expected);
    }

    #[test]
    fn cumsum_does_not_overflow_u32_range() {
        // u64 なら 10^9 を 10^5 個足しても溢れない（u32 なら溢れる規模）
        let s = cumsum(vec![1_000_000_000u64; 100_000]);
        assert_eq!(s[100_000], 100_000_000_000_000);
    }

    /// 2 次元累積和を素朴な二重ループの合計と全矩形で突き合わせる。
    fn brute_rect_sum(grid: &[Vec<i64>], r1: usize, c1: usize, r2: usize, c2: usize) -> i64 {
        grid[r1..r2]
            .iter()
            .map(|row| row[c1..c2].iter().sum::<i64>())
            .sum()
    }

    #[test]
    fn rect_sum_covers_every_rectangle() {
        let grid = vec![vec![1i64, -2, 3, 0], vec![4, 5, -6, 7], vec![0, 8, 9, -1]];
        let s = cumsum_2d(3, 4, &grid);
        for r1 in 0..=3 {
            for r2 in r1..=3 {
                for c1 in 0..=4 {
                    for c2 in c1..=4 {
                        assert_eq!(
                            rect_sum(&s, (r1, c1), (r2, c2)),
                            brute_rect_sum(&grid, r1, c1, r2, c2),
                            "矩形 [{r1}, {r2}) x [{c1}, {c2}) が合わない"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rect_sum_inclusive_agrees_with_half_open() {
        // 閉矩形 [1, 2] x [0, 1] と半開矩形 [1, 3) x [0, 2) は同じ範囲
        let s = cumsum_2d(3, 3, &[vec![1u64, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        assert_eq!(
            rect_sum_inclusive(&s, (1, 0), (2, 1)),
            rect_sum(&s, (1, 0), (3, 2))
        );
        assert_eq!(rect_sum_inclusive(&s, (1, 0), (2, 1)), 4 + 5 + 7 + 8);
    }

    #[test]
    fn cumsum_2d_works_on_unsigned() {
        // 符号なし型でも、構築もクエリも途中で桁借りしない
        let s = cumsum_2d_from_fn(3, 3, |r, c| ((r + c) % 2) as u32);
        assert_eq!(rect_sum(&s, (0, 0), (3, 3)), 4); // 市松模様の 1 の個数
        assert_eq!(rect_sum_inclusive(&s, (1, 1), (2, 2)), 2);
    }

    #[test]
    fn cumsum_2d_handles_non_square_and_edges() {
        // 非正方で行と列の取り違えを検出し、端ぴったりの矩形も取れる
        let s = cumsum_2d(1, 3, &[vec![1i64, 10, 100]]);
        assert_eq!(rect_sum(&s, (0, 0), (1, 3)), 111);
        assert_eq!(rect_sum(&s, (0, 2), (1, 3)), 100);
        assert_eq!(rect_sum(&s, (0, 3), (1, 3)), 0);
    }

    #[test]
    fn cumsum_2d_from_fn_matches_grid_version() {
        let grid = vec![vec![3i64, 1], vec![4, 1], vec![5, 9]];
        assert_eq!(
            cumsum_2d(3, 2, &grid),
            cumsum_2d_from_fn(3, 2, |r, c| grid[r][c])
        );
    }

    #[test]
    #[should_panic(expected = "rect_sum: 矩形が範囲外")]
    fn rect_sum_rejects_reversed_corners() {
        // 角を逆順に渡すと（debug ビルドでは）気づける
        let s = cumsum_2d(3, 3, &vec![vec![0i64; 3]; 3]);
        rect_sum(&s, (2, 2), (1, 1));
    }

    #[test]
    #[should_panic(expected = "cumsum_2d: グリッドの形")]
    fn cumsum_2d_rejects_mismatched_grid() {
        // h, w とグリッドの形がズレていたら気づける
        cumsum_2d(2, 3, &[vec![0i64; 3]]);
    }

    #[test]
    fn range_sum_covers_every_subinterval() {
        let xs = vec![5i64, -3, 8, 0, 2];
        let s = cumsum(xs.clone());
        for l in 0..=xs.len() {
            for r in l..=xs.len() {
                assert_eq!(range_sum(&s, l, r), xs[l..r].iter().sum::<i64>());
            }
        }
    }
}
