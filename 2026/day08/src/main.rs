fn main()
{
    use std::time::Instant;

    let input = include_str!("../example.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> String
{
    let mut iter = input.lines();
    let (_, ss) = iter.next().unwrap().split_once(": ").unwrap();
    let (_, s1) = iter.next().unwrap().split_once(": ").unwrap();
    let (_, s2) = iter.next().unwrap().split_once(": ").unwrap();

    let start  = s1.parse::<usize>().unwrap();
    let length = s2.parse::<usize>().unwrap();

    let mut n = 1;
    let mut seed = ss.to_string();
    while seed.len() < start + length {
        let i = n - 1;
        let s = &seed[i..i + n].to_string();
        s.chars().rev().for_each(|c| seed.push(c));
        n += 1;
    }

    seed[start - 1..start + length - 1].into()
}

fn part_two(input: &str) -> String
{
    let mut iter = input.lines();
    let (_, ss) = iter.next().unwrap().split_once(": ").unwrap();
    let (_, s1) = iter.next().unwrap().split_once(": ").unwrap();
    let (_, s2) = iter.next().unwrap().split_once(": ").unwrap();

    let start  = s1.parse::<usize>().unwrap();
    let length = s2.parse::<usize>().unwrap();

    let mut n = 1;
    let mut seed = ss.to_string();
    while seed.len() < (start + length) * 10 {
        let i = n - 1;
        let s = &seed[i..i + n].to_string();
        s.chars().rev().for_each(|c| seed.push(c));
        println!("{seed}");
        n += 1;
    }
    println!("{seed}");

    seed[start - 1..start + length - 1].into()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), "kqrbhfpvqrpfkqrb".to_string());
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), "dceacbed".to_string());
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), "edebcaac".to_string());
    }
}
