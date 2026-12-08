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

    let start  = s1.parse::<usize>().unwrap() + 100000000000000;
    let length = s2.parse::<usize>().unwrap();

    let seed = ss.to_string();
    let l1 = seed.len();

    // Figure out how many times we'd need to bump the seed to
    // generate a long enough string. 'l' is what the length of
    // the seed string would be after N appends.
    let mut n = 0;
    let mut l = 0;
    while l < start + length {
        n += 1;
        l = l1 + ((n * (n - 1)) / 2) + n;
    }

    // Extend the seed long enough to cover getting N characters
    // from position N.
    let mut m = 1;
    let mut seed = ss.to_string();
    while seed.len() < n * 2 {
        let i = m - 1;
        let s = &seed[i..i + m].to_string();
        s.chars().rev().for_each(|c| seed.push(c));
        m += 1;
    }

    // The password is located at an offset from the N position based
    // on what the length of the seed string would be and the password
    // start and length. Grab that chunk and reverse it and that's the
    // password.
    let i = n + l - start - length;
    let pword = seed[i..i + length].chars().rev().collect::<String>();

    pword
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
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), "bhffprqvpbhqkfqv".to_string());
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
