#![allow(dead_code)]
use std::collections::HashMap;

type Values<'a> = HashMap<&'a str, (i32, i32)>;
type Locations<'a> = HashMap<&'a str, Location<'a>>;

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
    let locs = load(input);
    let mut vals = HashMap::new();
    let shovel = locs.get("SHOVEL").unwrap();

    shovel.eval(&locs, &mut vals)
}

fn part_two(input: &str) -> (i32, i32)
{
    let locs = load(input);
    let mut vals = HashMap::new();
    let x = locs.get("X").unwrap();

    x.eval(&locs, &mut vals)
}

#[derive(Debug)]
enum Location<'a> {
    At(&'a str, i32, i32),
    From(&'a str, i32, i32, &'a str),
    Between(&'a str, &'a str, &'a str)
}

impl<'a> Location<'a> {
    fn eval(&self, locs: &Locations<'a>, vals: &mut Values<'a>) -> (i32, i32)
    {
        //println!("{:?}", self);
        if let Some(v) = vals.get(self.loc()) {
            *v
        } else {
            match self {
                Location::At(loc, x, y) => {
                    let p = (*x, *y);
                    vals.insert(loc, p);
                    p
                },
                Location::From(loc, dx, dy, a) => {
                    let act = locs.get(a).unwrap();
                    let (x1, y1) = act.eval(locs, vals);
                    let p = (x1 + dx, y1 + dy);
                    vals.insert(loc, p);
                    p
                }
                Location::Between(loc, a1, a2) => {
                    let act = locs.get(a1).unwrap();
                    let (x1, y1) = act.eval(locs, vals);
                    let act = locs.get(a2).unwrap();
                    let (x2, y2) = act.eval(locs, vals);
                    let dx = x1.abs_diff(x2) as i32;
                    let dy = y1.abs_diff(y2) as i32;
                    let p = (x1.min(x2) + dx / 2, y1.min(y2) + dy / 2);
                    vals.insert(loc, p);
                    p
                }
            }
        }
    }

    fn loc(&self) -> &str
    {
        match self {
            Location::At(loc, _, _)      => loc,
            Location::From(loc, _, _, _) => loc,
            Location::Between(loc, _, _) => loc,
        }
    }
}

fn load(input: &str) -> Locations<'_>
{
    input.lines()
        .map(|s| {
            let mut iter = s.split(' ');
            let loc = iter.next().unwrap();
            iter.next();    // is
            let act = iter.next().unwrap();
            if act == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<i32>().unwrap();
                let y = sy.parse::<i32>().unwrap();
                (loc, Location::At(loc, x, y))
            } else if act == "between" {
                let s1 = iter.next().unwrap();
                iter.next(); // and
                let s2 = iter.next().unwrap();
                (loc, Location::Between(loc, s1, s2))
            } else {
                let (sx, sy) = act.split_once(',').unwrap();
                let dx = sx.parse::<i32>().unwrap();
                let dy = sy.parse::<i32>().unwrap();
                iter.next(); // from
                let s1 = iter.next().unwrap();

                if s1 == "X" {
                    ("X", Location::From("X", -dx, -dy, loc))
                } else {
                    (loc, Location::From(loc, dx, dy, s1))

                }
            }
        })
        .collect()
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
