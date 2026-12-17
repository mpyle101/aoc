#![allow(dead_code)]

use std::collections::HashSet;
use pathfinding::prelude::Matrix;

type Pos = (usize, usize);  // (row, col)
type Board = Matrix<Tile>;

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> usize
{
    let mut board = load(input);
    deduce(&mut board);

    print_time(&board)
}

fn part_two(input: &str) -> usize
{
    let mut board = load(input);

    let mut count = 0;
    while count != count_damaged(&board) {
        count = count_damaged(&board);
        deduce(&mut board);
         reduce(&mut board);
    }

    print_time(&board)
}

fn load(input: &str) -> Board
{
    let tiles = input.replace("\n", "").chars()
        .map(|c| Tile::new(c))
        .collect::<Vec<_>>();

    let mut m = Matrix::square_from_vec(tiles).unwrap();
    let nrows = m.rows;
    let ncols = m.columns;

    // Set the corners
    if !m[(0, 0)].is_blockage() { m[(0, 0)] = Tile::new('F') };
    if !m[(0, ncols - 1)].is_blockage() { m[(0, ncols - 1)] = Tile::new('7') };
    if !m[(nrows - 1, 0)].is_blockage() { m[(nrows - 1, 0)] = Tile::new('L') };
    if !m[(nrows - 1, ncols - 1)].is_blockage() { m[(nrows - 1, ncols - 1)] = Tile::new('J') };

    for p in get_damaged(&m) {
        let (r, c) = p;

        if r == 0 { m[p].edges[0] = Some(false) }
        if c == 0 { m[p].edges[3] = Some(false) }
        if r == nrows - 1 { m[p].edges[2] = Some(false) }
        if c == ncols - 1 { m[p].edges[1] = Some(false) }

        // N, E, S, W
        for dir in 0..4 {
            let opp = (dir as usize + 2) % 4;
            let q = tile_at((r, c), dir);
            if let Some(t) = m.get(q) && let Some(d) = t.edges[opp] {
                m[p].edges[dir] = Some(d);
            }
        }
    }

    m
}

fn count_damaged(board: &Board) -> usize
{
    board.items()
        .filter(|(_, t)| t.is_damaged())
        .count()
}

fn get_damaged(board: &Board) -> Vec<Pos>
{
    board.items()
        .filter(|(_, t)| t.is_damaged())
        .map(|(p, _)| p)
        .collect()
}

fn deduce(board: &mut Board)
{
    let mut updated = true;

    while updated {
        updated = false;

        for p in get_damaged(&board) {
            updated |= update_by_pairs(board, p, true);
            updated |= update_by_pairs(board, p, false);
        }
    }
}

fn update_by_pairs(board: &mut Board, p: Pos, state: bool) -> bool
{
    let mut updated = false;

    let st = board[p].state(state);
    if st.count_ones() == 2 {
        let opp = !st & Tile::ALL;
        for dir in bits(opp) {
            // It we have two set edges, the others must be the opposite
            board[p].edges[dir] = Some(!state);
            if let Some(adj) = board.get_mut(tile_at(p, dir)) {
                // Set the opposite edge to tile state on the adjacent tile
                adj.edges[(dir + 2) % 4] = Some(!state);
            }
            updated = true;
        }
    }

    updated
}

fn reduce(board: &mut Board)
{
    for p in get_damaged(&board) {
        let pts = board.neighbours(p, false).collect::<Vec<_>>();

        if let Some(tile) = board.get(tile_at(p, 0)) {
            match tile.edges[2] {
                Some(true) | None => {
                    update_by_cycle(board, p, 0, &pts);
                }
                Some(false) => {}
            }
        }
        if let Some(tile) = board.get(tile_at(p, 1)) {
            match tile.edges[3] {
                Some(true) | None => {
                    update_by_cycle(board, p, 1, &pts);
                }
                Some(false) => {}
            }
        }
        if let Some(tile) = board.get(tile_at(p, 2)) {
            match tile.edges[0] {
                Some(true) | None => {
                    update_by_cycle(board, p, 2, &pts);
                }
                Some(false) => {}
            }
        }
        if let Some(tile) = board.get(tile_at(p, 3)) {
            match tile.edges[1] {
                Some(true) | None => {
                    update_by_cycle(board, p, 3, &pts);
                }
                Some(false) => {}
            }
        }
    }
}

fn update_by_cycle(board: &mut Board, p: Pos, dir: usize, pts: &[Pos]) -> bool
{
    let mut updated = false;

    let p1 = tile_at(p, dir);
    if let Some(tile) = board.get(p1) && tile.is_trace() {
        let (cycle, p2, steps) = walk(&board, p1, dir);
        if cycle {
            block_tiles(board, p, p1);
            updated = true;
        } else if pts.contains(&p2) && steps > 1 {
            block_tiles(board, p, p2);
            updated = true;
        }
    }

    updated
}

fn block_tiles(board: &mut Board, p1: Pos, p2: Pos)
{
    let dr = p2.0 as i32 - p1.0 as i32;
    let dc = p2.1 as i32 - p1.1 as i32;
    match (dr, dc) {
        (-1,  0) => {
            board[p1].edges[0] = Some(false);
            board[p2].edges[2] = Some(false);
        }
        ( 0,  1) => {
            board[p1].edges[1] = Some(false);
            board[p2].edges[3] = Some(false);
        }
        ( 1,  0) => {
            board[p1].edges[2] = Some(false);
            board[p2].edges[0] = Some(false);
        }
        ( 0, -1) => {
            board[p1].edges[3] = Some(false);
            board[p2].edges[1] = Some(false);
        }
        _ => {}
    }
}

fn walk(board: &Board, mut p: Pos, mut dir: usize) -> (bool, Pos, i32)
{
    use std::collections::HashSet;

    let mut visited = HashSet::new();

    let mut steps = 0;
    while board[p].is_trace() {
        steps += 1;
        if !visited.insert(p) {
            return (true, p, steps)
        }
        let mut st = board[p].state(true);
        // Turn off where we came from.
        st &= !(1 << (dir + 2) % 4);
        if let Some(d) = bits(st).next() {
            dir = d;
            p = tile_at(p, dir);
        } else {
            break;
        }
    }

    (false, p, steps)
}

fn connected(board: &Board, p: Pos) -> HashSet<Pos>
{
    use std::collections::VecDeque;

    let mut visited = HashSet::new();
    let mut q = VecDeque::from([p]);

    while let Some(p1) = q.pop_front() {
        if visited.insert(p1) && let Some(tile) = board.get(p1) {
            let st = tile.state(true);
            bits(st)
                .map(|dir| tile_at(p1, dir))
                .for_each(|p2| { q.push_back(p2); })
        }
    }

    visited
}

fn bits(mut bits: u8) -> impl Iterator<Item = usize>
{
    std::iter::from_fn(move || {
        if bits == 0 {
            return None;
        }

        let bit = bits.trailing_zeros() as usize;
        bits &= bits - 1;

        Some(bit)
    })
}

fn tile_at((r, c): Pos, dir: usize) -> Pos
{
   match dir {
        0 => (r.wrapping_sub(1), c),    // N
        1 => (r, c + 1),                // E
        2 => (r + 1, c),                // S
        3 => (r, c.wrapping_sub(1)),    // W
        _ => (r, c)
    }
}

fn print_time(board: &Board) -> usize
{
    board.items()
        .map(|((r, c), t)| t.print_time() * (1 + r + (c * 1000)))
        .sum()
}

fn print(board: &Board)
{
    board.iter().for_each(|r| {
        r.iter().for_each(|t| print!("{t}"));
        println!();
    });
    println!();
}

#[derive(Clone, Debug)]
struct Tile {
    // N, E, S, W
    pub edges: [Option<bool>;4],
}

impl Tile {
    const ALL: u8 = 0b1111;
    const BLOCKAGE: [Option<bool>;4] = [Some(false);4];

    fn new(c: char) -> Self
    {
        let mut edges = [Some(false), Some(false), Some(false), Some(false)];

        match c {
            '|' => { edges[0] = Some(true); edges[2] = Some(true); }
            '-' => { edges[1] = Some(true); edges[3] = Some(true); }
            'F' => { edges[1] = Some(true); edges[2] = Some(true); }
            '7' => { edges[2] = Some(true); edges[3] = Some(true); }
            'L' => { edges[0] = Some(true); edges[1] = Some(true); }
            'J' => { edges[0] = Some(true); edges[3] = Some(true); }
            '.' => { edges = [None, None, None, None] }
            _ => {}
        };

        Self { edges }
    }

    fn state(&self, state: bool) -> u8
    {
        self.edges.iter()
            .enumerate()
            .filter(|(_, e)| **e == Some(state))
            .fold(0, |st, (i, _)| st | 1u8 << i)
    }

    fn is_trace(&self) -> bool
    {
        !(self.is_blockage() || self.is_damaged())
    }

    fn is_damaged(&self) -> bool
    {
        self.edges.iter().any(|e| e.is_none())
    }

    fn is_blockage(&self) -> bool
    {
        self.edges == Tile::BLOCKAGE
    }

    fn print_time(&self) -> usize
    {
        match self.edges {
            [Some(true), Some(false), Some(true), Some(false)] => 2,    // |
            [Some(false), Some(true), Some(false), Some(true)] => 3,    // -
            [Some(false), Some(true), Some(true), Some(false)] => 5,    // F
            [Some(false), Some(false), Some(true), Some(true)] => 7,    // 7
            [Some(true), Some(true), Some(false), Some(false)] => 11,   // L
            [Some(true), Some(false), Some(false), Some(true)] => 13,   // J
            _ => 0,
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        let c = match self.edges {
            [Some(true), Some(false), Some(true), Some(false)]   => '|',
            [Some(false), Some(true), Some(false), Some(true)]   => '-',
            [Some(false), Some(true), Some(true), Some(false)]   => 'F',
            [Some(false), Some(false), Some(true), Some(true)]   => '7',
            [Some(true), Some(true), Some(false), Some(false)]   => 'L',
            [Some(true), Some(false), Some(false), Some(true)]   => 'J',
            [Some(false), Some(false), Some(false), Some(false)] => '#',
            _ => '.',
        };

        write!(f, "{c}")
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
        assert_eq!(part_two(input), 8683480323);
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
