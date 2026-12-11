fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> i64
{
    input.lines()
        .fold(2026, |mut acc, line| {
            let v = line.split(' ').collect::<Vec<_>>();
            if v[2] == "acc" {
                let n = v[4].parse::<i64>().unwrap();
                if v.len() == 5 {
                    acc = acc + n
                } else {
                    let m = v[8].parse::<i64>().unwrap();
                    if v[7] == ">" && acc > m {
                        acc = acc + n
                    } else if v[7] == "<" && acc < m {
                        acc = acc + n
                    }
                }
            } else {
                let n = v[2].parse::<i64>().unwrap();
                if v.len() == 5 {
                    acc = n - acc;
                } else {
                    let m = v[8].parse::<i64>().unwrap();
                    if v[7] == ">" && acc > m {
                        acc = n - acc
                    } else if v[7] == "<" && acc < m {
                        acc = n - acc
                    }
                }
            }

            acc
        })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 1997740);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 3545);
    }
}
