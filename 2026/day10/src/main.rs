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
        let v = load(&m);

        let n = v.iter()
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
        let v = load(&m);

        let paths = v.iter()
            .map(|(a, b)| dfs(*a, |p| neighbors(&m, p), |p| p == b).unwrap())
            .collect::<Vec<_>>();

        let start = v.iter().map(|(a, _)| *a).collect::<Vec<_>>();
        let goal  = v.iter().map(|(_, b)| *b).collect::<Vec<_>>();

        let (_, n) = astar(
            &start,
            |v| neighbors_multi(&m, &v).into_iter().map(|p| (p, 1)),
            |v| distance(&v, &paths),
            |v| *v == goal
        ).unwrap();
        steps *= n;
    }

    steps
}

fn neighbors(m: &Matrix<char>, (r, c): &(i32, i32)) -> Vec<(i32, i32)>
{
    let p = (*r as usize, *c as usize);
    m.neighbours(p, false)
        .filter(|p| m[p] != '#')
        .map(|(r, c)| (r as i32, c as i32))
        .collect()
}

fn neighbors_multi(m: &Matrix<char>, pts: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>>
{
    let v = pts.iter()
        .map(|p| neighbors(m, p))
        .collect::<Vec<_>>();

    let mut st = vec![];
    for (r, c) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let v1 = pts.iter()
            .zip(v.iter())
            .map(|(&(row, col), n)| {
                let p = (row + r, col + c);
                if n.contains(&p) { p } else { (row, col) }
            })
            .collect::<Vec<_>>();
        if v1 != pts {
            st.push(v1)
        }
    }

    st
}

fn distance(pts: &[(i32, i32)], paths: &[Vec<(i32, i32)>]) -> i32
{
    let v = pts.iter()
        .enumerate()
        .filter_map(|(i, p1)| paths[i].iter().position(|p2| p2 == p1).map(|n| (i, n)))
        .map(|(i, n)| paths[i].len() - n)
        .collect::<Vec<_>>();

    if v.is_empty() { 0 } else { *v.iter().max().unwrap() as i32 }
}

fn load(m: &Matrix<char>) -> Vec<((i32, i32), (i32, i32))>
{
    let mut iter = m.iter().skip(1);
    let robots = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == '@')
        .map(|(col, _)| (1i32, col as i32));

    let mut iter = m.iter().rev().skip(1);
    let shelters = iter.next().unwrap().iter()
        .enumerate()
        .filter(|(_, c)| **c == 'S')
        .map(|(col, _)| ((m.rows - 2) as i32, col as i32));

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
