#![allow(dead_code)]

use pathfinding::prelude::Matrix;

type Board = Matrix<u8>;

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
    let board = load(input);
    let board = deduce(&board);

    get_print_time(&board)
}

fn part_two(input: &str) -> usize
{
    let board = load(input);
    let board = deduce(&board);
    //let board = reduce(&board);
    print(&board);

    get_print_time(&board)
}

fn load(input: &str) -> Board
{
    let s = input.replace("\n", "");
    return Matrix::square_from_vec(s.bytes().collect()).unwrap()
}

fn deduce(board: &Board) -> Board
{
    let mut b = board.clone();
    let mut damaged = get_damaged(&board).collect::<Vec<_>>();

    let mut count = 0;
    let mut traces = Vec::with_capacity(6);

    while count != damaged.len() {
        count = damaged.len();

        for n in 0..damaged.len() {
            let p = damaged[n];
            if calc_traces(&b, p, &mut traces) == 1 {
                b[p] = traces[0];
            }
            traces.clear();
        }

        damaged.clear();
        damaged.extend(get_damaged(&b));
    }

    b
}

fn get_damaged(board: &Board) -> impl Iterator<Item = (usize, usize)>
{
    board.items().filter(|(_, v)| **v == b'.').map(|(p, _)| p)
}

fn calc_traces(b: &Board, (row, col): (usize, usize), v: &mut Vec<u8>) -> usize
{
    let [t, l, b, r] = [
        if row == 0 { b'#' } else { b[(row - 1, col)] },
        if col == 0 { b'#' } else { b[(row, col - 1)] },
        if row == b.rows - 1 { b'#' } else { b[(row + 1, col)] },
        if col == b.columns - 1 { b'#' } else { b[(row, col + 1)] },
    ];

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

fn has_cycle(b: &Board, p: (usize, usize)) -> bool
{
    match b[p] {
        b'|' => cycle_at(&b, p, 'A'),
        b'_' => cycle_at(&b, p, 'R'),
        b'F' => cycle_at(&b, p, 'B'),
        b'7' => cycle_at(&b, p, 'B'),
        b'L' => cycle_at(&b, p, 'B'),
        b'J' => cycle_at(&b, p, 'B'),
        _ => false
    }
}

fn cycle_at(b: &Board, mut p: (usize, usize), mut d: char) -> bool
{
    let start = p;
    while let Some((next_p, next_d)) = next_tile(b, p, d) {
        if next_p == start {
            return true
        }
        (p, d) = (next_p, next_d)
    }

    false
}

fn next_tile(b: &Board, (r, c): (usize, usize), d: char) -> Option<((usize, usize), char)>
{
    match (b[(r, c)], d) {
        (b'|', 'A') => Some(((r + 1, c), 'A')),
        (b'|', 'B') => Some(((r - 1, c), 'B')),
        (b'-', 'L') => Some(((r, c + 1), 'L')),
        (b'-', 'R') => Some(((r, c - 1), 'R')),
        (b'F', 'R') => Some(((r + 1, c), 'A')),
        (b'F', 'B') => Some(((r, c + 1), 'L')),
        (b'7', 'L') => Some(((r + 1, c), 'A')),
        (b'7', 'B') => Some(((r, c - 1), 'R')),
        (b'L', 'A') => Some(((r, c + 1), 'L')),
        (b'L', 'R') => Some(((r - 1, c), 'B')),
        (b'J', 'L') => Some(((r - 1, c), 'B')),
        (b'J', 'A') => Some(((r, c - 1), 'R')),
        _ => None
    }
}

fn get_print_time(board: &Board) -> usize
{
    board.items().map(|((r, c), v)| calc_time(r, c, *v)).sum()
}

fn calc_time(r: usize, c: usize, v: u8) -> usize
{
    let n = match v {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0
    };

    n * (1 + r + (c * 1000))
}

fn print(board: &Board)
{
    board.iter().for_each(|r| {
        r.iter().for_each(|c| print!("{}", *c as char));
        println!();
    });
    println!();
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
