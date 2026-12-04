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

fn part_one(input: &str) -> u32
{
    let mut nrows = 0;
    let mut ncols = 0;
    let grid = input.lines()
        .inspect(|l| { nrows += 1; ncols = l.len() })
        .fold(Vec::with_capacity(20000), |mut v, l| { v.extend_from_slice(l.as_bytes()); v });

    let mut count = 0;
    for (i, _) in grid.iter().enumerate().filter(|(_, c)| **c == b'#') {
        let r = i / ncols;
        let c = i % ncols;

        for l in 1..ncols - c {
            let i1 = r * ncols + (c + l) % ncols;
            let i2 = (r + l) * ncols + c % ncols;
            let i3 = (r + l) * ncols + (c + l) % ncols;

            if i1 < grid.len() && i2 < grid.len() && i3 < grid.len() {
                count += (grid[i1] == b'#' && grid[i2] == b'#' && grid[i3] == b'#') as u32;
            }
        }
    }

    count
}

fn part_two(input: &str) -> usize
{
    use std::collections::HashSet;

    let mut ncols = 0;
    let mut nrows = 0;

    let trees = input.lines()
        .zip(0i32..)
        .fold(HashSet::new(), |mut set, (s, row)| {
            ncols = s.len() as i32;
            nrows += 1;

            s.chars()
                .zip(0i32..)
                .filter(|(c, _)| *c == '#')
                .for_each(|(_, col)| { set.insert((row, col)); });

            set
        });

    let mut count = 0;
    for &(r, c) in trees.iter() {
        let l = nrows - r;
        count += squares((r, c), l, nrows, ncols).iter()
            .filter(|sq| sq.iter().all(|pt| trees.contains(pt)))
            .count();
    }

    count
}

fn squares((r, c): (i32, i32), l: i32, nrows: i32, ncols: i32) -> Vec<[(i32, i32); 3]>
{
    let mut v = vec![];

    // Initial square
    v.push([(r, c + l), (r + l, c + l), (r + l, c)]);

    // Rotations through 90 degrees
    for a in 0..=l.min(c) {
        for b in 1..=l.min(ncols - c) {
            if r + a + b > nrows { continue }
            if a * a + b * b <= l * l {
                v.push([
                    (r + a, c + b),
                    (r + a + b, c + b - a),
                    (r + b, c - a),
                ]);
            }
        }
    }

    v
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 394);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 1968);
    }

    #[test]
    fn example_part_one_1()
    {
        let input = include_str!("../example1_1.txt");
        assert_eq!(part_one(input), 1);
    }

    #[test]
    fn example_part_one_2()
    {
        let input = include_str!("../example1_2.txt");
        assert_eq!(part_one(input), 2);
    }

    #[test]
    fn example_part_one_5()
    {
        let input = include_str!("../example1_5.txt");
        assert_eq!(part_one(input), 5);
    }

    #[test]
    fn example_part_one_30()
    {
        let input = include_str!("../example1_30.txt");
        assert_eq!(part_one(input), 30);
    }

    #[test]
    fn example_part_two_1()
    {
        let input = include_str!("../example2_1.txt");
        assert_eq!(part_two(input), 1);
    }

    #[test]
    fn example_part_two_5()
    {
        let input = include_str!("../example2_5.txt");
        assert_eq!(part_two(input), 5);
    }

    #[test]
    fn example_part_two_6()
    {
        let input = include_str!("../example2_6.txt");
        assert_eq!(part_two(input), 6);
    }

    #[test]
    fn example_part_two_196()
    {
        let input = include_str!("../example2_196.txt");
        assert_eq!(part_two(input), 196);
    }
}
