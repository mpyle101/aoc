#![allow(dead_code)]
use std::collections::HashMap;

type Cache<'a> = HashMap<&'a str, (i32, i32)>;
type Instructions<'a> = HashMap<&'a str, Instruction<'a>>;
type InstructionList<'a> = HashMap<&'a str, Vec<Instruction<'a>>>;

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {:?} ({:?})", result, t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {:?} ({:?})", result, t.elapsed());
}

fn part_one(input: &str) -> (i32, i32)
{
    use Instruction::*;

    let mut cache = Cache::new();
    let m: Instructions = input.lines()
        .map(|line| {
            let mut iter = line.split(' ');
            let l = iter.next().unwrap();
            iter.next();    // is
            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<i32>().unwrap();
                let y = sy.parse::<i32>().unwrap();
                cache.insert(l, (x, y));
                (l, At(l, x, y))
            } else if s == "between" {
                let s1 = iter.next().unwrap();
                iter.next(); // and
                let s2 = iter.next().unwrap();
                (l, Between(l, s1, s2))
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<i32>().unwrap();
                let dy = sy.parse::<i32>().unwrap();
                iter.next(); // from
                let s1 = iter.next().unwrap();
                (l, From(l, dx, dy, s1))
            }
        })
        .collect();

    let shovel = m.get("SHOVEL").unwrap();

    shovel.eval(&m, &mut cache).unwrap()
}

fn part_two(input: &str) -> (i32, i32)
{
    use Instruction::*;

    let mut cache = Cache::new();
    let _m: InstructionList = input.lines()
        .fold(HashMap::new(), |mut m, line| {
            let mut iter = line.split(' ');
            let l = iter.next().unwrap();
            iter.next();    // is
            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<i32>().unwrap();
                let y = sy.parse::<i32>().unwrap();
                cache.insert(l, (x, y));
                m.entry(l).or_default().push(At(l, x, y));
            } else if s == "between" {
                let s1 = iter.next().unwrap();
                iter.next(); // and
                let s2 = iter.next().unwrap();
                m.entry(l).or_default().push(Between(l, s1, s2));
                m.entry(s1).or_default().push(LeftOf(s1, l, s2));
                m.entry(s2).or_default().push(RightOf(s2, s1, l));
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<i32>().unwrap();
                let dy = sy.parse::<i32>().unwrap();
                iter.next(); // from
                let s1 = iter.next().unwrap();
                m.entry(l).or_default().push(From(l, dx, dy, s1));
                m.entry(s1).or_default().push(From(s1, -dx, -dy, l));
            }

            m
        });

    (0, 0)
}

#[derive(Debug)]
enum Instruction<'a> {
    At(&'a str, i32, i32),
    From(&'a str, i32, i32, &'a str),
    LeftOf(&'a str, &'a str, &'a str),
    RightOf(&'a str, &'a str, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn eval(&self, m: &Instructions<'a>, cache: &mut Cache<'a>) -> Option<(i32, i32)>
    {
        use Instruction::*;

        if let Some(v) = cache.get(self.label()) {
            Some(*v)
        } else {
            match self {
                At(_, x, y) => Some((*x, *y)),
                From(l, dx, dy, a) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let p = (x1 + *dx, y1 + *dy);

                    cache.insert(l, p);
                    Some(p)
                }
                LeftOf(l, a, b) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(b)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    let p = (x1 - dx, y1 - dy);

                    cache.insert(l, p);
                    Some(p)
                }
                RightOf(l, a, b) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(b)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    let p = (x1 + dx, y1 + dy);

                    cache.insert(l, p);
                    Some(p)
                }
                Between(l, a, b) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(b)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    let p = (x1 + dx / 2, y1 + dy / 2);

                    cache.insert(l, p);
                    Some(p)
                }
            }
        }

    }

    fn label(&self) -> &str
    {
        use Instruction::*;

        match self {
            At(s, ..)      => s,
            From(s, ..)    => s,
            LeftOf(s, ..)  => s,
            RightOf(s, ..) => s,
            Between(s, ..) => s,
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
        assert_eq!(part_one(input), (11866, 13526));
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), (10185, 13797));
    }
}
