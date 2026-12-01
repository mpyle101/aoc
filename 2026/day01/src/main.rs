fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {} ({:?})", result, t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {} ({:?})", result, t.elapsed());
}

fn part_one(input: &str) -> u64
{
    use std::collections::HashMap;

    let ids = input.lines()
        .flat_map(|s| s.parse::<u64>())
        .fold(HashMap::new(), |mut m, n| { *m.entry(n).or_insert(0) += 1; m });
    let mut v: Vec<_> = ids.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));


    v.iter().take(3).map(|(n, _)| *n).product()
}

fn part_two(input: &str) -> u64
{
    use std::collections::HashMap;

    let ids = input.lines()
        .flat_map(|s| s.parse::<u64>())
        .fold(HashMap::new(), |mut m, n| { *m.entry(n).or_insert(0) += 1; m });
    let mut v: Vec<_> = ids.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1));


    v.iter().take(3).map(|(n, _)| *n).product()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 136963232);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 482478000);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 186276);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 193050);
    }
}
