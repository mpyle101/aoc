use std::collections::HashSet;
use std::fmt;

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
    use std::collections::HashSet;

    let btns = buttons(input);

    let mut results = HashSet::new();

    for btn1 in &btns {
        let n1 = btn1.press(0);
        results.insert(n1);

        for btn2 in &btns {
            let n2 = btn2.press(n1);
            results.insert(n2);

            for btn3 in &btns {
                let n3 = btn3.press(n2);
                results.insert(n3);
            }
        }
    }

    results.iter().clone().sum()
}

fn part_two(input: &str) -> u32
{
    use pathfinding::prelude::dfs;

    let btns = buttons(input);

    let mut results = HashSet::with_capacity(1000);

    // Empiricially we only need to run these nine to capture
    // all the numbers we can hit.
    for v in (9990..=9999).rev() {
        if !results.contains(&v) {
            let _ = dfs(0, |n| neighbors(*n, &btns, &mut results), |n| *n == v);
        }
    }

    results.iter().cloned().sum()
}

fn neighbors(v: u32, btns: &[Button], results: &mut HashSet<u32>) -> Vec<u32>
{
    btns.iter()
        .map(|btn| btn.press(v))
        .filter(|n| *n != v)
        .inspect(|n| { results.insert(*n); })
        .collect()
}

fn buttons(input: &str) -> Vec<Button>
{
    use Button::*;

    input.split(' ')
        .map(|s| {
            let s1 = &s[1..s.len() - 1].as_bytes();
            if s1.len() == 1 {
                Literal(s1[0] - b'0')
            } else if s1 == b"oct" {
                Octal
            } else if s1 == b"bksp" {
                Backspace
            } else if s1[0] == b'*' {
                Multiply(s1[1] - b'0')
            } else if s1[0] == b'/' {
                Divide(s1[1] - b'0')
            } else {
                Replace(s1[0] - b'0', s1[3] - b'0')
            }
        })
        .collect()
}

#[derive(Debug)]
enum Button {
    Literal(u8),
    Octal,
    Backspace,
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8)
}

impl Button {
    fn press(&self, mut v: u32) -> u32
    {
        use Button::*;

        let v1 = match self {
            Literal(n)  => v * 10 + *n as u32,
            Multiply(n) => v * *n as u32,
            Divide(n)   => v / *n as u32,
            Backspace   => if v == 0 { 0 } else { v / 10 }
            Octal       => {
                let mut d = 1;
                let mut n = 0;
                while v > 0 {
                    let digit = v % 8;
                    n += digit * d;
                    v /= 8;
                    d *= 10;
                }

                n
            }
            Replace(n1, n2) if v == 0 => if *n1 == 0 { *n2 as u32 } else { 0 },
            Replace(n1, n2) => {
                let mut d = 1;
                let mut n = 0;
                while v > 0 {
                    let digit = v % 10;
                    n += if digit == *n1 as u32 { *n2 as u32 * d} else { digit * d };
                    v /= 10;
                    d *= 10;
                }

                n
            }
        };

        // Screen can only display 4 digits
        if v1 > 9999 { v } else { v1 }
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result
    {
        use Button::*;

        match self {
            Literal(n)  => write!(f, "[{n}]"),
            Multiply(n) => write!(f, "[*{n}]"),
            Divide(n)   => write!(f, "[/{n}]"),
            Backspace   => write!(f, "[bksp]"),
            Octal       => write!(f, "[oct]"),
            Replace(n1, n2) => write!(f, "[{n1}->{n2}]"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 23672);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 40676585);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 4268);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 35332647);
    }
}
