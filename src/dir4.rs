//! グリッド上の上下左右の向き `Dir4`。
//!
//! 向きを状態に持つ探索（直進・曲がる制約、向き替えコスト付きの 0-1 BFS など）や、
//! "UDLR" の移動列を読む・出力する問題で使う。
//! `Hash` を実装しているので、`(r, c, Dir4)` をそのまま pathfinding の状態にできる。

/// 上下左右の向き。
///
/// ```
/// use atcoder_rust::dir4::Dir4;
///
/// assert_eq!(Dir4::Up.delta(), (-1, 0));
/// assert_eq!(Dir4::Right.to_char(), 'R');
/// assert_eq!(Dir4::from_char('L'), Dir4::Left);
/// assert_eq!(Dir4::Down.opposite(), Dir4::Up);
/// // ALL の並びと index は一致する
/// assert!(Dir4::ALL.iter().enumerate().all(|(i, d)| d.index() == i));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Dir4 {
    Up,
    Down,
    Left,
    Right,
}

impl Dir4 {
    /// 4 方向すべて。`for dir in Dir4::ALL` で回す。
    pub const ALL: [Dir4; 4] = [Dir4::Up, Dir4::Down, Dir4::Left, Dir4::Right];

    /// `ALL` の中での位置（0..4）。配列の添字や状態番号に使う。
    pub fn index(self) -> usize {
        match self {
            Dir4::Up => 0,
            Dir4::Down => 1,
            Dir4::Left => 2,
            Dir4::Right => 3,
        }
    }

    /// 1 歩で動く (行の増分, 列の増分)。
    pub fn delta(self) -> (isize, isize) {
        match self {
            Dir4::Up => (-1, 0),
            Dir4::Down => (1, 0),
            Dir4::Left => (0, -1),
            Dir4::Right => (0, 1),
        }
    }

    /// 'U' / 'D' / 'L' / 'R'。
    pub fn to_char(self) -> char {
        match self {
            Dir4::Up => 'U',
            Dir4::Down => 'D',
            Dir4::Left => 'L',
            Dir4::Right => 'R',
        }
    }

    /// 'U' / 'D' / 'L' / 'R' から向きを作る。それ以外の文字は panic。
    pub fn from_char(ch: char) -> Dir4 {
        match ch {
            'U' => Dir4::Up,
            'D' => Dir4::Down,
            'L' => Dir4::Left,
            'R' => Dir4::Right,
            _ => panic!("Dir4::from_char: UDLR 以外の文字 {ch:?}"),
        }
    }

    /// 逆向き（180 度回転）。
    pub fn opposite(self) -> Dir4 {
        match self {
            Dir4::Up => Dir4::Down,
            Dir4::Down => Dir4::Up,
            Dir4::Left => Dir4::Right,
            Dir4::Right => Dir4::Left,
        }
    }

    /// h 行 × w 列の盤面で、(r, c) からこの向きに 1 歩進んだマス。盤外なら None。
    /// 壁の判定は呼び出し側で `.filter(..)` を繋ぐ。
    ///
    /// ```
    /// use atcoder_rust::dir4::Dir4;
    ///
    /// // 2x3 盤面
    /// assert_eq!(Dir4::Down.step(2, 3, 0, 0), Some((1, 0)));
    /// assert_eq!(Dir4::Up.step(2, 3, 0, 0), None); // 上は盤外
    /// assert_eq!(Dir4::Right.step(2, 3, 1, 2), None); // 右は盤外
    /// assert_eq!(Dir4::Left.step(2, 3, 1, 2), Some((1, 1)));
    /// ```
    pub fn step(self, h: usize, w: usize, r: usize, c: usize) -> Option<(usize, usize)> {
        let (dr, dc) = self.delta();
        let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        (nr < h && nc < w).then_some((nr, nc))
    }
}
