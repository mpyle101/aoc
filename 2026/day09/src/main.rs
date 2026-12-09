#![allow(dead_code)]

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
    let mut nrows = 0;
    let mut ncols = 0;
    let mut board = input.lines()
        .inspect(|l| { nrows += 1; ncols = l.len() })
        .fold(Vec::with_capacity(20000), |mut v, l| {
            v.extend_from_slice(l.as_bytes()); v
        });

    let mut damaged = board.iter()
        .enumerate()
        .filter(|(_, c)| **c == b'.')
        .map(|(i, _)| i)
        .collect::<Vec<_>>();

    let mut count = 0;
    let mut traces = Vec::with_capacity(6);

    while count != damaged.len() {
        count = damaged.len();
        for n in 0..damaged.len() {
            let i = damaged[n];
            if calc_traces(&mut traces, i, &board, nrows, ncols) == 1 {
                board[i] = traces[0];
            }
            traces.clear();
        }

        damaged.clear();
        board.iter()
            .enumerate()
            .filter(|(_, c)| **c == b'.')
            .for_each(|(i, _)| damaged.push(i));
    }

    board.iter()
        .enumerate()
        .map(|(i, c)| print_time(i, *c, ncols))
        .sum()
}

fn part_two(input: &str) -> usize
{
    let mut nrows = 0;
    let mut ncols = 0;
    let mut board = input.lines()
        .inspect(|l| { nrows += 1; ncols = l.len() })
        .fold(Vec::with_capacity(20000), |mut v, l| {
            v.extend_from_slice(l.as_bytes()); v
        });

    let mut damaged = board.iter()
        .enumerate()
        .filter(|(_, c)| **c == b'.')
        .map(|(i, _)| i)
        .collect::<Vec<_>>();

    let mut count = 0;
    let mut traces = Vec::with_capacity(6);

    while count != damaged.len() {
        count = damaged.len();
        for n in 0..damaged.len() {
            let i = damaged[n];
            if calc_traces(&mut traces, i, &board, nrows, ncols) == 1 {
                board[i] = traces[0];
            }
            traces.clear();

            //println!("{i}: {:?}", [t as char, l as char, b as char, r as char]);
            //println!("T: {:?}", traces.iter().map(|c| *c as char).collect::<Vec<_>>());
        }

        damaged = board.iter()
            .enumerate()
            .filter(|(_, c)| **c == b'.')
            .map(|(i, _)| i)
            .collect::<Vec<_>>();

        //print(&board, ncols);
    }

    board.iter()
        .enumerate()
        .map(|(i, c)| print_time(i, *c, ncols))
        .sum()
}

fn neighbors(i: usize, b: &[u8], nrows: usize, ncols: usize) -> [u8;4]
{
    let mut a = [b'#';4]; // top, left, bottom, right

    let (r, c) = (i / ncols, i % ncols);

    if r > 0 { a[0] = b[i - ncols] }
    if c > 0 { a[1] = b[i - 1] }
    if r < nrows - 1 { a[2] = b[i + ncols] }
    if c < ncols - 1 { a[3] = b[i + 1] }

    a
}

fn calc_traces(v: &mut Vec<u8>, i: usize, b: &[u8], nrows: usize, ncols: usize) -> usize
{
    let [t, l, b, r] = neighbors(i, &b, nrows, ncols);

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

fn print(b: &[u8], ncols: usize)
{
    b.iter().enumerate().for_each(|(i, c)|
        if (i + 1) % ncols == 0 {
            println!("{}", *c as char);
        } else {
            print!("{}", *c as char);
        }
    );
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
