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

    let t = Instant::now();
    let result = part_one_a(input);
    println!("Part 1a: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> u32
{
    use std::collections::HashMap;

    let ids = input.lines()
        .flat_map(|s| s.parse::<u32>())
        .fold(HashMap::new(), |mut m, n| { *m.entry(n).or_insert(0) += 1; m });
    let mut v: Vec<_> = ids.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));

    v.iter().take(3).map(|(n, _)| *n).product()
}

fn part_two(input: &str) -> u32
{
    use std::collections::HashMap;

    let ids = input.lines()
        .flat_map(|s| s.parse::<u32>())
        .fold(HashMap::new(), |mut m, n| { *m.entry(n).or_insert(0) += 1; m });
    let mut v: Vec<_> = ids.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1));

    v.iter().take(3).map(|(n, _)| *n).product()
}

fn part_one_a(input: &str) -> usize
{
    let mut counts = [0;1000];

    input.lines()
        .flat_map(|s| s.parse::<usize>())
        .for_each(|n| counts[n] += 1);

    let mut highest = [0;3];
    for (i, &n) in counts.iter().enumerate() {
        if n > counts[highest[0]] {
            if n > counts[highest[2]] {
                highest[0] = highest[1];
                highest[1] = highest[2];
                highest[2] = i;
            } else if n > counts[highest[1]] {
                highest[0] = highest[1];
                highest[1] = i;
            } else {
                highest[0] = i;
            }
        }
    }

    highest.iter().product()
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
        assert_eq!(part_two(input), 482478000);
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
