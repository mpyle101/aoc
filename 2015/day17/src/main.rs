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

fn part_one(input: &str) -> u32
{
    let containers = load(input);

    (1u32..(1 << containers.len()))
        .fold(0, |acc, mut n| {
            let mut v = 0;
            while let Some(i) = n.lowest_one() {
                v += containers[i as usize];
                if v > 150 { break; }

                n &= !(1 << i);
            }
            acc + (v == 150) as u32
        })
}

fn part_two(input: &str) -> usize
{
    let containers = load(input);

    let mut v = (1..(1 << containers.len()))
        .flat_map(|n: u32| {
            let mut m = n;
            let mut v = 0;
            while let Some(i) = m.lowest_one() {
                v += containers[i as usize];
                if v > 150 { break; }

                m &= !(1 << i);
            }
            if v == 150 { Some(n.count_ones()) } else { None }
        })
        .collect::<Vec<_>>();
    v.sort_unstable();

    let n = v[0];
    v.iter().take_while(|m| **m == n).count()
}

fn load(input: &str) -> Vec<i32>
{
    input.lines()
        .flat_map(|s| s.parse::<i32>())
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 4372);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 4);
    }
}