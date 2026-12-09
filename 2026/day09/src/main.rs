#![allow(dead_code)]

fn main()
{
    use std::time::Instant;

    let input = include_str!("../example1.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> usize
{
    let mut nrows = 0;
    let mut ncols = 0;
    let v = input.lines()
        .inspect(|l| { nrows += 1; ncols = l.len() })
        .fold(Vec::with_capacity(20000), |mut v, l| {
            v.extend_from_slice(l.as_bytes()); v
        });
    let board = Board::new(v, nrows, ncols);

    let board = deduce(&board);
    board.print_time()
}

fn part_two(input: &str) -> usize
{
    use pathfinding::prelude::dfs;

    let mut nrows = 0;
    let mut ncols = 0;
    let v = input.lines()
        .inspect(|l| { nrows += 1; ncols = l.len() })
        .fold(Vec::with_capacity(20000), |mut v, l| {
            v.extend_from_slice(l.as_bytes()); v
        });
    let board = Board::new(v, nrows, ncols);

    let board = deduce(&board);
    let p = dfs(
        (0, board),
        |(i, b)| boards(b, *i),
        |(_, b)| connected(b)
    ).unwrap();

    let b = &p.last().unwrap().1;
    b.print_time()
}

fn boards(b: &Board, i: usize) -> Vec<(usize, Board)>
{
    if !b.safe(i) { return vec![] }
    if b[i] != b'.' { return vec![(i + 1, b.clone())] }

    let mut traces = Vec::with_capacity(6);
    calc_traces(b, i, &mut traces);

    traces.iter()
        .fold(vec![], |mut v, c| {
            let mut b1 = b.clone();
            b1[i] = *c;
            let board = deduce(&b1);
            v.push((i + 1, board));
            v
        })
}

fn deduce(b: &Board) -> Board
{
    let mut board = b.clone();
    let mut damaged = b.damaged().collect::<Vec<_>>();

    let mut count = 0;
    let mut traces = Vec::with_capacity(6);

    while count != damaged.len() {
        count = damaged.len();

        for n in 0..damaged.len() {
            let i = damaged[n];
            if calc_traces(&board, i, &mut traces) == 1 {
                board[i] = traces[0];
            }
            traces.clear();
        }

        damaged.clear();
        damaged.extend(board.damaged());
    }

    board
}

fn connected(b: &Board) -> bool
{
    use std::collections::HashSet;

    if b.damaged().count() != 0 {
        return false;
    }

    let mut visited = HashSet::from([0]);
    let (mut i, mut d) = b.next_tile(0, 'U');

    while visited.insert(i) {
        (i, d) = b.next_tile(i, d);
    }

    visited.len() == b.len() - b.rocks
}

fn calc_traces(b: &Board, i: usize, v: &mut Vec<u8>) -> usize
{
    let [t, l, b, r] = b.neighbors(i);

    if (t == b'.' || t == b'|' || t == b'F' || t == b'7') &&
       (l == b'.' || l == b'|' || l == b'7' || l == b'J' || l == b'#') &&
       (b == b'.' || b == b'|' || b == b'L' || b == b'J') &&
       (r == b'.' || r == b'|' || r == b'F' || r == b'L' || r == b'#') {
           v.push(b'|');
       }

    if (t == b'.' || t == b'-' || t == b'L' || t == b'J' || t == b'#') &&
       (l == b'.' || l == b'-' || l == b'F' || l == b'L') &&
       (b == b'.' || b == b'-' || b == b'F' || b == b'7' || b == b'#') &&
       (r == b'.' || r == b'-' || r == b'7' || r == b'J') {
           v.push(b'-');
       }

    if (t == b'.' || t == b'-' || t == b'L' || t == b'J' || t == b'#') &&
       (l == b'.' || l == b'|' || l == b'7' || l == b'J' || l == b'#') &&
       (b == b'.' || b == b'|' || b == b'L' || b == b'J') &&
       (r == b'.' || r == b'-' || r == b'7' || r == b'J') {
           v.push(b'F');
       }

    if (t == b'.' || t == b'-' || t == b'L' || t == b'J' || t == b'#') &&
       (l == b'.' || l == b'-' || l == b'F' || l == b'L') &&
       (b == b'.' || b == b'|' || b == b'L' || b == b'J') &&
       (r == b'.' || r == b'|' || r == b'F' || r == b'L' || r == b'#') {
           v.push(b'7');
       }

    if (t == b'.' || t == b'|' || t == b'7' || t == b'F') &&
       (l == b'.' || l == b'|' || l == b'7' || l == b'J' || l == b'#') &&
       (b == b'.' || b == b'-' || b == b'7' || b == b'F' || b == b'#') &&
       (r == b'.' || r == b'-' || r == b'7' || r == b'J') {
           v.push(b'L');
       }

    if (t == b'.' || t == b'|' || t == b'7' || t == b'F') &&
       (l == b'.' || l == b'-' || l == b'L' || l == b'F') &&
       (b == b'.' || b == b'-' || b == b'7' || b == b'F' || b == b'#') &&
       (r == b'.' || r == b'|' || r == b'L' || r == b'F' || r == b'#') {
           v.push(b'J');
       }

    v.len()
}

fn print_time(i: usize, c: u8, ncols: usize) -> usize
{
    let n = match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0
    };

    let (r, c) = (i / ncols, i % ncols);
    n * (1 + r + (c * 1000))
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct Board {
    tiles: Vec<u8>,
    nrows: usize,
    ncols: usize,
    pub rocks: usize,
}

impl Board {
    fn new(tiles: Vec<u8>, nrows: usize, ncols: usize) -> Self
    {
        let rocks = tiles.iter().filter(|c| **c == b'#').count();
        Self { tiles, nrows, ncols, rocks }
    }

    fn len(&self) -> usize
    {
        self.tiles.len()
    }

    fn pos(&self, i: usize) -> (usize, usize)
    {
        (i / self.ncols, i % self.ncols)
    }

    fn safe(&self, i: usize) -> bool
    {
        i < self.nrows * self.ncols
    }

    fn damaged(&self) -> impl Iterator<Item = usize>
    {
        self.tiles.iter()
            .enumerate()
            .filter(|(_, c)| **c == b'.')
            .map(|(i, _)| i)
    }

    fn neighbors(&self, i: usize) -> [u8;4]
    {
        let mut a = [b'#';4]; // top, left, bottom, right

        let (r, c) = self.pos(i);

        if r > 0 { a[0] = self[i - self.ncols] }
        if c > 0 { a[1] = self[i - 1] }
        if r < self.nrows - 1 { a[2] = self[i + self.ncols] }
        if c < self.ncols - 1 { a[3] = self[i + 1] }

        a
    }

    fn next_tile(&self, i: usize, d: char) -> (usize, char)
    {
        match (self[i], d) {
            (b'|', 'D') => (i + self.ncols, 'D'),
            (b'|', 'U') => (i - self.ncols, 'U'),
            (b'-', 'L') => (i + 1, 'L'),
            (b'-', 'R') => (i - 1, 'R'),
            (b'F', 'R') => (i + self.ncols, 'D'),
            (b'F', 'U') => (i + 1, 'L'),
            (b'7', 'L') => (i + self.ncols, 'D'),
            (b'7', 'U') => (i - 1, 'R'),
            (b'L', 'D') => (i + 1, 'L'),
            (b'L', 'R') => (i - self.ncols, 'U'),
            (b'J', 'L') => (i - self.ncols, 'U'),
            (b'J', 'D') => (i - 1, 'R'),
            _ => panic!()
        }
    }

    fn print_time(&self) -> usize
    {
        self.tiles.iter()
            .enumerate()
            .map(|(i, c)| print_time(i, *c, self.ncols))
            .sum()
    }

    fn print(&self)
    {
        self.tiles.iter().enumerate().for_each(|(i, c)|
            if (i + 1) % self.ncols == 0 {
                println!("{}", *c as char);
            } else {
                print!("{}", *c as char);
            }
        );
        println!();
    }
}

impl std::ops::Index<usize> for Board {
    type Output = u8;

    fn index(&self, i: usize) -> &Self::Output
    {
        &self.tiles[i]
    }
}

impl std::ops::IndexMut<usize> for Board {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output
    {
        &mut self.tiles[i]
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 7917584989);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 7917584989);
    }

    #[test]
    fn example_part_one_1()
    {
        let input = include_str!("../example1.txt");
        assert_eq!(part_one(input), 290521);
    }

    #[test]
    fn example_part_one_2()
    {
        let input = include_str!("../example2.txt");
        assert_eq!(part_one(input), 1853455);
    }

    #[test]
    fn example_part_two_1()
    {
        let input = include_str!("../example1.txt");
        assert_eq!(part_two(input), 662985);
    }

    #[test]
    fn example_part_two_2()
    {
        let input = include_str!("../example2.txt");
        assert_eq!(part_two(input), 2663193);
    }
}
