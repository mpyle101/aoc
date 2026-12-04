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
        .map(|pat| {
            if is_simple(pat) {
                1
            } else {
                let start = (0, "".to_string());
                bfs(&start, |(i, s)| neighbors(*i, &s, pat), |(_, s)| success(&s, pat))
                    .unwrap()
                    .len() - 1  // the vector contains the initial state.
            }
        })
        .sum()
}

fn part_two(input: &str) -> usize
{
    use pathfinding::prelude::bfs;

    let pat = input.replace("\n", "");

    let start = (0, "".to_string());
    bfs(&start, |(i, s)| neighbors(*i, &s, &pat), |(_, s)| success(&s, &pat))
        .unwrap()
        .len() - 1  // the vector contains the initial state.
}

fn is_simple(s: &str) -> bool
{
    let n = s.chars().filter(|c| *c == '?').count();
    if n == s.len() || n == s.len() - 1 {
        true
    } else {
        let v = s.chars()
            .filter(|c| *c != '?')
            .collect::<Vec<_>>();
        let c1 = v[0];
        v.iter().skip(1).all(|c2| *c2 == c1)
    }
}

fn neighbors(i: usize, s: &str, pat: &str) -> Vec<(usize, String)>
{
    let mut v = vec![];

    let c = pat.chars().nth(i).unwrap();
    if c == '?' {
        "roygbv".chars()
            .for_each(|c2| {
                let mut s2 = s.to_string(); s2.push(c2);
                v.push((i + 1, s2));
            })
    } else {
        let mut s2 = s.to_string(); s2.push(c);
        v.push((i + 1, s2));
    }

    v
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
        assert_eq!(part_two(input), 8148);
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
        assert_eq!(part_one(input), 16);
    }
}
