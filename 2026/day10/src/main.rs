use std::collections::HashMap;
use pathfinding::prelude::Matrix;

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
    use pathfinding::prelude::dfs;

    let mut steps = 1;

    for s in input.split("\n\n") {
        let m = Matrix::from_rows(s.lines().map(|s| s.chars())).unwrap();
        let (robots, shelters) = load(&m);

        let n = robots.iter()
            .zip(shelters.iter())
            .map(|(a, b)| {
                let p = dfs(*a, |p| neighbors(&m, p), |p| p == b).unwrap();
                p.len() - 1
            })
            .sum::<usize>();

        steps *= n;
    }

    steps
}

fn part_two(input: &str) -> i32
{
    use pathfinding::prelude::{astar, dfs};

    let mut steps = 1;

    for s in input.split("\n\n") {
        let m = Matrix::from_rows(s.lines().map(|s| s.chars())).unwrap();
        let (robots, shelters) = load(&m);

        let paths = robots.iter()
            .zip(shelters.iter())
            .map(|(a, b)| dfs(*a, |p| neighbors(&m, p), |p| p == b).unwrap())
            .map(|v| {
                let n = v.len();
                HashMap::from_iter(
                    v.iter().enumerate().map(|(i, p)| (*p, n - i))
                )
            })
            .collect::<Vec<_>>();

        let (_, n) = astar(
            &robots,
            |v| neighbors_multi(&m, &v).into_iter().map(|p| (p, 1)),
            |v| distance(&v, &paths),
            |v| *v == shelters
        ).unwrap();
        steps *= n;
    }

    steps
}

fn neighbors(m: &Matrix<char>, (r, c): &(i32, i32)) -> Vec<(i32, i32)>
{
    m.neighbours((*r as usize, *c as usize), false)
        .filter(|p| m[p] != '#')
        .map(|(r, c)| (r as i32, c as i32))
        .collect()
}

fn neighbors_multi(m: &Matrix<char>, pts: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>>
{
    let mut st = Vec::with_capacity(4);
    for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let v = pts.iter()
            .map(|&(r, c)| {
                let p = (r + dr, c + dc);
                if m[(p.0 as usize, p.1 as usize)] != '#' { p } else { (r, c)}
            })
            .collect::<Vec<_>>();
        st.push(v)
    }

    st
}

fn distance(pts: &[(i32, i32)], paths: &[HashMap<(i32, i32), usize>]) -> i32
{
    pts.iter()
        .enumerate()
        .filter_map(|(i, p)| paths[i].get(p))
        .max()
        .map_or(0, |n| *n as i32)
}

fn load(m: &Matrix<char>) -> (Vec<(i32, i32)>, Vec<(i32, i32)>)
{
    let mut iter = m.iter().skip(1);
    let robots = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == '@')
        .map(|(col, _)| (1i32, col as i32))
        .collect();

    let mut iter = m.iter().rev().skip(1);
    let shelters = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == 'S')
        .map(|(col, _)| ((m.rows - 2) as i32, col as i32))
        .collect();

    (robots, shelters)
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
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 745915392);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 48384);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 11424);
    }
}
