#![allow(dead_code)]
use std::collections::{HashMap, HashSet};

type Cache<'a> = HashMap<&'a str, (i32, i32)>;
type Visited<'a> = HashSet<&'a str>;
type Formulas<'a> = HashMap<&'a str, Formula<'a>>;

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
    use Formula::*;

    let mut cache = Cache::new();
    let m: Formulas = input.lines()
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
    use Formula::*;

    let mut b = vec![];

    let mut cache = Cache::new();
    let mut v = input.lines()
        .fold(Vec::new(), |mut v, line| {
            let mut iter = line.split(' ');
            let l = iter.next().unwrap();
            iter.next();    // is
            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<i32>().unwrap();
                let y = sy.parse::<i32>().unwrap();
                cache.insert(l, (x, y));
            } else if s == "between" {
                let s1 = iter.next().unwrap();
                iter.next(); // and
                let s2 = iter.next().unwrap();
                b.push((l, s1, s2));
                v.push(Between(l, s1, s2));
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<i32>().unwrap();
                let dy = sy.parse::<i32>().unwrap();
                iter.next(); // from
                let s1 = iter.next().unwrap();
                v.push(From(l, dx, dy, s1));
                v.push(From(s1, -dx, -dy, l));
            }

            v
        });

    extend_formulas(&mut b, &mut v);

    let mut count = 0;
    while count != cache.len() {
        count = cache.len();
        v.iter().for_each(|i| { i.calc(&mut cache); });
    }

    println!("{:?}", cache.contains_key("X"));

    (0, 0)
}

fn extend_formulas<'a>(b: &mut Vec<(&'a str, &'a str, &'a str)>, v: &mut Vec<Formula<'a>>)
{
    use Formula::*;

    b.sort_by(|a, b| a.0.cmp(b.0));
    for i in 0..b.len() - 2 {
        let a = b[i];
        let b = b[i+1];

        if a.0 == b.0 && (a.1 != b.1 || a.2 != b.2) {
            v.push(Between(a.0, b.1, b.2));
            v.push(Between(b.0, a.1, b.1));

            if a.1 == b.2 || a.2 == b.1 {
                // Nonsense rules
                // ("BVFPC", "SGQH", "SVQ") ("BVFPC", "SVQ", "GTG")
                break;
            }

            if a.1 == a.2 || b.1 == b.2 {
                if a.1 != b.1 {
                    v.push(From(a.1, 0, 0, b.1));
                    v.push(From(b.1, 0, 0, a.1));
                } else {
                    v.push(From(a.2, 0, 0, b.2));
                    v.push(From(b.2, 0, 0, a.2));
                }
            }
        }
    }

    b.sort_by(|a, b| a.1.cmp(b.1));
    for i in 0..b.len() - 2 {
        let a = b[i];
        let b = b[i+1];

        if a.1 == b.1 && a.2 == b.2 {
            v.push(From(a.0, 0, 0, b.0));
            v.push(From(b.0, 0, 0, a.0));
        }
    }

    b.iter().for_each(|(l, s1, s2)| {
        v.push(LeftOf(s1, l, s2));
        v.push(RightOf(s2, s1, l));
    })
}

#[derive(Debug, Eq, PartialEq)]
enum Formula<'a> {
    At(&'a str, i32, i32),
    From(&'a str, i32, i32, &'a str),
    LeftOf(&'a str, &'a str, &'a str),
    RightOf(&'a str, &'a str, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Formula<'a> {
    fn eval(&self, m: &Formulas<'a>, cache: &mut Cache<'a>) -> Option<(i32, i32)>
    {
        use Formula::*;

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
                    let p = ((x1 + x2) / 2, (y1 + y2) / 2);

                    cache.insert(l, p);
                    Some(p)
                }
            }
        }
    }

    fn calc(&self, cache: &mut Cache<'a>) -> Option<(i32, i32)>
    {
        use Formula::*;

        match self {
            At(_, x, y) => Some((*x, *y)),
            From(l, dx, dy, a) => {
                let (x1, y1) = cache.get(a)?;
                let p = (x1 + *dx, y1 + *dy);
                cache.insert(l, p);
                Some(p)
            }
            LeftOf(l, a, b) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(b)?;
                let dx = x2 - x1;
                let dy = y2 - y1;
                let p = (x1 - dx, y1 - dy);
                cache.insert(l, p);
                Some(p)
            }
            RightOf(l, a, b) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(b)?;
                let dx = x2 - x1;
                let dy = y2 - y1;
                let p = (x1 + dx, y1 + dy);
                cache.insert(l, p);
                Some(p)
            }
            Between(l, a, b) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(b)?;
                let p = ((x1 + x2) / 2, (y1 + y2) / 2);
                cache.insert(l, p);
                Some(p)
            }
        }
    }

    fn label(&self) -> &str
    {
        use Formula::*;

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
