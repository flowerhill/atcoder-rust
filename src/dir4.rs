//! グリッド上の上下左右の向き `Dir4` と、「マス + 向き」を通し番号にする `GridDirIds`。
//!
//! 向きを状態に持つ探索（直進・曲がる制約、向き替えコスト付きの 0-1 BFS など）や、
//! "UDLR" の移動列を読む・出力する問題で使う。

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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

/// 「マス (r, c) にいて、直前に向き dir で動いた」という状態と、通し番号 0..h*w*4 の相互変換。
/// 状態を `BfsTree` などの頂点番号として使うときに使う。番号は `(r * w + c) * 4 + dir.index()`。
///
/// ```
/// use atcoder_rust::dir4::{GridDirIds, Dir4};
///
/// let ids = GridDirIds::new(2, 3);
/// assert_eq!(ids.len(), 24);
/// assert_eq!(ids.id(1, 2, Dir4::Right), 23);
/// assert_eq!(ids.cell_dir(23), (1, 2, Dir4::Right));
/// // 全番号で往復が一致する
/// assert!((0..ids.len()).all(|v| {
///     let (r, c, dir) = ids.cell_dir(v);
///     ids.id(r, c, dir) == v
/// }));
/// ```
#[derive(Clone, Copy)]
pub struct GridDirIds {
    h: usize,
    w: usize,
}

impl GridDirIds {
    pub fn new(h: usize, w: usize) -> Self {
        Self { h, w }
    }

    /// 状態の総数 h * w * 4。
    pub fn len(&self) -> usize {
        self.h * self.w * 4
    }

    /// 状態が 1 つも無い（h か w が 0）か。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 状態 (r, c, dir) の番号。
    pub fn id(&self, r: usize, c: usize, dir: Dir4) -> usize {
        debug_assert!(
            r < self.h && c < self.w,
            "GridDirIds::id: 盤外のマス (r, c) = ({r}, {c}), 盤面 = {}x{}",
            self.h,
            self.w
        );
        (r * self.w + c) * 4 + dir.index()
    }

    /// 番号 v の状態 (r, c, dir)。`id` の逆変換。
    pub fn cell_dir(&self, v: usize) -> (usize, usize, Dir4) {
        debug_assert!(
            v < self.len(),
            "GridDirIds::cell_dir: 範囲外の番号 v = {v}, 状態数 = {}",
            self.len()
        );
        let cell = v / 4;
        (cell / self.w, cell % self.w, Dir4::ALL[v % 4])
    }
}
