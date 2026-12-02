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

fn part_one(input: &str) -> u32
{
    input.chars()
        .fold((0, 0), |(i, n), c| {
            let ix = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                 _  => panic!(),
            };

            let d = (ix + 6 - i) % 6;
            (ix, n + if d == 0 { 6 } else { d })
        }).1
}

fn part_two(input: &str) -> u32
{
    let mut counts = [0;6];
    for c in input.chars() {
        let i = match c {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
             _  => panic!(),
        };

        counts[i] += 1;
    }

    counts.iter()
        .fold((6, 0), |(n, d), c| {
            if *c > 0 {
                (5, d + n + ((c - 1) * 6))
            } else {
                (n - 1, d)
            }
        }).1
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 3604);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 5965);
    }

    #[test]
    fn example_part_one_obbvb()
    {
        assert_eq!(part_one("obbvb"), 16);
    }

    #[test]
    fn example_part_one_roygbv()
    {
        assert_eq!(part_one("roygbv"), 11);
    }

    #[test]
    fn example_part_one_vbgyor()
    {
        assert_eq!(part_one("vbgyor"), 30);
    }

    #[test]
    fn example_part_one_vvvvvv()
    {
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn example_part_two_rybryb()
    {
        assert_eq!(part_two("rybryb"), 32);
    }

    #[test]
    fn example_part_two_vrvbvg()
    {
        assert_eq!(part_two("vrvbvg"), 33);
    }

    #[test]
    fn example_part_two_groovyyoyo()
    {
        assert_eq!(part_two("groovyyoyo"), 55);
    }

    #[test]
    fn example_part_two_roygbvroygbvroygbv()
    {
        assert_eq!(part_two("roygbvroygbvroygbv"),103);
    }
}
