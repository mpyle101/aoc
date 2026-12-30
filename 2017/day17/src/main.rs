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

fn part_one(input: &str) -> i32
{
    use std::collections::VecDeque;

    let steps = input.parse::<usize>().unwrap();

    let mut q = VecDeque::from([0]);
    (1..2018).for_each(|n| {
        q.rotate_left(steps % q.len());
        q.push_back(n);
    });

    q[0]
}

fn part_two(input: &str) -> i32
{
    use std::collections::VecDeque;

    let steps = input.parse::<usize>().unwrap();

    let mut q = VecDeque::from([0]);
    (1..50_000_000).for_each(|n| {
        q.rotate_left(steps % q.len());
        q.push_back(n);
    });

    let i = q.iter().position(|v| *v == 0).unwrap();
    q[i + 1]
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 1670);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 2316253);
    }
}
