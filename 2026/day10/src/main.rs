use pathfinding::prelude::Matrix;

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> usize
{
    use pathfinding::prelude::dfs;

    let mut steps = 1;

    for s in input.split("\n\n") {
        let m = Matrix::from_rows(s.lines().map(|s| s.chars())).unwrap();
        let v = load(&m);

        steps *= v.iter()
            .map(|(a, b)| {
                dfs(*a, |p| neighbors(&m, p), |p| p == b)
                .unwrap()
                .len() - 1
            })
            .sum::<usize>();
    }

    steps
}

fn neighbors(m: &Matrix<char>, p: &(usize, usize)) -> Vec<(usize, usize)>
{
    let v = m.neighbours(*p, false)
        .filter(|p| m[p] == '.' || m[p] == 'S')
        .collect();
    v
}

fn load(m: &Matrix<char>) -> Vec<((usize, usize), (usize, usize))>
{
    let mut iter = m.iter().skip(1);
    let robots = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == '@')
        .map(|(col, _)| (1usize, col));
    let mut iter = m.iter().rev().skip(1);
    let shelters = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == 'S')
        .map(|(col, _)| (m.rows - 2, col));

    robots.zip(shelters).collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 36457574400);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 48384);
    }
}
