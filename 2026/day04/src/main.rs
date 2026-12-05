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
    use pathfinding::prelude::bfs;

    input.lines()
        .map(|bc| {
            if is_simple(bc) {
                1
            } else {
                let start = (0, "".to_string());
                bfs(&start, |(i, s)| neighbors(*i, &s, bc), |(_, s)| success(&s, bc))
                    .unwrap()
                    .len() - 1  // the vector contains the initial state.
            }
        })
        .sum()
}

fn part_two(input: &str) -> usize
{
    let bc = input.replace("\n", "");

    for n in 1..bc.len() / 2 {
        if bc.chars()
            .skip(n)
            .zip(bc[0..n].chars().cycle())
            .all(|(c1, c2)| c1 == c2 || c1 == '?' || c2 == '?') {
                return n
            }
    }

    0
}

fn part_one_a(input: &str) -> usize
{
    input.lines()
        .map(|bc| {
            (1..=bc.len())
                .find(|&n| valid(bc, n))
                .unwrap()
        })
        .sum()
}

fn part_two_a(input: &str) -> usize
{
    let bc = input.replace("\n", "");

    (1..=bc.len()).find(|&n| valid(&bc, n)).unwrap()
}

fn is_simple(s: &str) -> bool
{
    let n = s.chars().filter(|c| *c == '?').count();
    if n == s.len() || n == s.len() - 1 {
        true
    } else {
        let c1 = s.chars().find(|c| *c != '?').unwrap();
        s.chars().all(|c2| c2 == c1 || c2 == '?')
    }
}

fn neighbors(i: usize, s: &str, pat: &str) -> Vec<(usize, String)>
{
    let c = pat.chars().nth(i).unwrap();
    if c == '?' {
        "roygbv".chars()
            .map(|c2| (i + 1, format!("{s}{c2}")))
            .collect()
    } else {
        vec![(i + 1, format!("{s}{c}"))]
    }
}

fn success(s: &str, pat: &str) -> bool
{
    if s.is_empty() {
        false
    } else {
        pat.chars()
            .zip(s.chars().cycle())
            .all(|(c1, c2)| c1 == c2 || c1 == '?')
    }
}

fn valid(bc: &str, n: usize) -> bool
{
    let mut slots = vec![None; n];

    for (i, c) in bc.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let slot = i % n;
        let color = &mut slots[slot];

        if let Some(existing) = color {
            if *existing != c {
                return false;
            }
        } else {
            *color = Some(c);
        }
    }

    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 8148);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 1705);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example1.txt");
        assert_eq!(part_one(input), 16);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example2.txt");
        assert_eq!(part_two(input), 16);
    }
}
