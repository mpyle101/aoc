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

    let mut cache = Cache::new();
    let mut v = input.lines()
        .fold(Vec::new(), |mut v, line| {
            let mut iter = line.split(' ');
            let a = iter.next().unwrap();
            iter.next();    // is
            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<i32>().unwrap();
                let y = sy.parse::<i32>().unwrap();
                cache.insert(a, (x, y));
            } else if s == "between" {
                let b = iter.next().unwrap();
                iter.next(); // and
                let c = iter.next().unwrap();
                v.push(Between(a, b, c));
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<i32>().unwrap();
                let dy = sy.parse::<i32>().unwrap();
                iter.next(); // from
                let b = iter.next().unwrap();
                v.push(From(a, dx, dy, b));
            }

            v
        });
    extend_formulas(&mut v);
    v.iter().for_each(|f| println!("{f:?}"));

    let mut count = 0;
    while count != cache.len() {
        count = cache.len();
        v.iter().for_each(|i| { i.calc(&mut cache); });
    }

    println!("\n{cache:?}\n");

    println!("{}", cache.len());
    println!("{:?}", cache.contains_key("X"));

    (0, 0)
}

fn extend_formulas<'a>(v: &mut Vec<Formula<'a>>)
{
    use Formula::*;

    let mut q = vec![];
    for i in 0..v.len() {
        let f = &v[i];
        match f {
            From(a, dx, dy, b) => {
                q.push(From(b, -dx, -dy, a))
            }
            Between(a, b, c) => {
                q.push(LeftOf(b, a, c));
                q.push(RightOf(c, a, b));
            }
            _ => {}
        }
    }
    for i in 0..v.len() - 1 {
        for j in i+1..v.len() {
            match (&v[i], &v[j]) {
                (Between(m, a, b), Between(n, c, d)) => {
                    if m == n && a == c {
                        q.push(From(b, 0, 0, d));
                        q.push(From(d, 0, 0, b));
                    }
                    if m == n && b == d {
                        q.push(From(a, 0, 0, c));
                        q.push(From(c, 0, 0, a));
                    }
                    if a == c && b == d {
                        q.push(From(m, 0, 0, d));
                        q.push(From(m, 0, 0, n));
                    }
                    if m == n && a != c && b != d {
                        q.push(ReflectA(a, b, d, d));
                        q.push(ReflectB(b, a, d, d));
                        q.push(ReflectC(c, a, b, d));
                        q.push(ReflectD(d, a, b, c));
                    }
                }
                _ => {}
            }
        }
    }

    v.extend(q);
    v.sort();
    v.dedup();

    let mut count = 0;
    while count != v.len() {
        count = v.len();
        let mut q = vec![];

        for i in 0..v.len() - 1 {
            for j in i+1..v.len() {
                match (&v[i], &v[j]) {
                    (From(a1, dx1, dy1, b1), From(a2, dx2, dy2, b2)) => {
                        if dx1 == dx2 && dy1 == dy2 {
                            if a1 == a2 {
                                q.push(From(b1, 0, 0, b2));
                                q.push(From(b2, 0, 0, b1));
                            }
                            if b1 == b2 {
                                q.push(From(a1, 0, 0, a2));
                                q.push(From(a2, 0, 0, a1));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        v.extend(q);
        v.sort();
        v.dedup();
    }

    let mut fm = v.iter()
        .filter(|f| {
            match f { From(..) => true, _ => false }
        })
        .map(|f| {
            match f { From(a, _, _, b) => ((*a, *b), f.clone()), _ => panic!() }
        })
        .collect::<HashMap<_, _>>();

    let mut count = 0;
    while count != v.len() {
        count = v.len();
        let mut q = vec![];

        for i in 0..v.len() - 1 {
            for j in i+1..v.len() {
                match (&v[i], &v[j]) {
                    (Between(m, a, b), Between(n, c, d)) => {
                        if let Some(f_ab) = fm.get(&(a, b)) {
                            let f_ab = f_ab.clone();
                            if let Some(f_cd) = fm.get(&(c, d)) {
                                let f_cd = f_cd.clone();
                                match (f_ab, f_cd) {
                                    (From(_, x1, y1, _), From(_, x2, y2, _)) => {
                                        if x1 == x2 && y1 == y2 {
                                            q.push(From(m, x1, y1, n));
                                            q.push(From(n, x1, y1, n));
                                            fm.insert((m, n), From(m, x1, y1, n));
                                            fm.insert((n, m), From(n, x1, y1, m));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if let Some(f_ac) = fm.get(&(a, c)) {
                            let f_ac = f_ac.clone();
                            if let Some(f_bd) = fm.get(&(b, d)) {
                                let f_bd = f_bd.clone();
                                match (f_ac, f_bd) {
                                    (From(_, x1, y1, _), From(_, x2, y2, _)) => {
                                        if x1 == x2 && y1 == y2 {
                                            q.push(From(m, x1, y1, n));
                                            q.push(From(n, x1, y1, n));
                                            fm.insert((m, n), From(m, x1, y1, n));
                                            fm.insert((n, m), From(n, x1, y1, m));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if let Some(f_ac) = fm.get(&(a, c)) {
                            let f_ac = f_ac.clone();
                            if let Some(f_mn) = fm.get(&(m, n)) {
                                let f_mn = f_mn.clone();
                                match (f_ac, f_mn) {
                                    (From(_, x1, y1, _), From(_, x2, y2, _)) => {
                                        if x1 == x2 && y1 == y2 {
                                            q.push(From(b, x1, y1, d));
                                            q.push(From(d, x1, y1, b));
                                            fm.insert((b, d), From(b, x1, y1, d));
                                            fm.insert((d, b), From(d, x1, y1, b));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if let Some(f_bd) = fm.get(&(b, d)) {
                            let f_bd = f_bd.clone();
                            if let Some(f_mn) = fm.get(&(m, n)) {
                                let f_mn = f_mn.clone();
                                match (f_bd, f_mn) {
                                    (From(_, x1, y1, _), From(_, x2, y2, _)) => {
                                        if x1 == x2 && y1 == y2 {
                                            q.push(From(a, x1, y1, c));
                                            q.push(From(c, x1, y1, a));
                                            fm.insert((a, c), From(a, x1, y1, c));
                                            fm.insert((c, a), From(c, x1, y1, a));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        v.extend(q);
        v.sort();
        v.dedup();
    }

}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
enum Formula<'a> {
    At(&'a str, i32, i32),
    From(&'a str, i32, i32, &'a str),
    LeftOf(&'a str, &'a str, &'a str),
    RightOf(&'a str, &'a str, &'a str),
    Between(&'a str, &'a str, &'a str),
    ReflectA(&'a str, &'a str, &'a str, &'a str),
    ReflectB(&'a str, &'a str, &'a str, &'a str),
    ReflectC(&'a str, &'a str, &'a str, &'a str),
    ReflectD(&'a str, &'a str, &'a str, &'a str),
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
                ReflectA(a, b, c, d) => {
                    let ins = m.get(b)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(c)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let ins = m.get(d)?;
                    let (x3, y3) = ins.eval(m, cache)?;
                    let p = (x3 - x1 + x2, y3 - y1 + y2);

                    cache.insert(a, p);
                    Some(p)
                }
                ReflectB(b, a, c, d) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(c)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let ins = m.get(d)?;
                    let (x3, y3) = ins.eval(m, cache)?;
                    let p = (x3 - x1 + x2, y3 - y1 + y2);

                    cache.insert(b, p);
                    Some(p)
                }
                ReflectC(c, a, b, d) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(b)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let ins = m.get(d)?;
                    let (x3, y3) = ins.eval(m, cache)?;
                    let p = (x1 - x3 + x2, y1 - y3 + y2);

                    cache.insert(c, p);
                    Some(p)
                }
                ReflectD(d, a, b, c) => {
                    let ins = m.get(a)?;
                    let (x1, y1) = ins.eval(m, cache)?;
                    let ins = m.get(b)?;
                    let (x2, y2) = ins.eval(m, cache)?;
                    let ins = m.get(c)?;
                    let (x3, y3) = ins.eval(m, cache)?;
                    let p = (x1 - x3 + x2, y1 - y3 + y2);

                    cache.insert(d, p);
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
            ReflectA(a, b, c, d) => {
                let (x1, y1) = cache.get(b)?;
                let (x2, y2) = cache.get(c)?;
                let (x3, y3) = cache.get(d)?;
                let p = (x3 - x1 + x2, y3 - y1 + y2);
                cache.insert(a, p);
                Some(p)
            }
            ReflectB(b, a, c, d) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(c)?;
                let (x3, y3) = cache.get(d)?;
                let p = (x3 - x1 + x2, y3 - y1 + y2);
                cache.insert(b, p);
                Some(p)
            }
            ReflectC(c, a, b, d) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(b)?;
                let (x3, y3) = cache.get(d)?;
                let p = (x1 - x3 + x2, y1 - y3 + y2);
                cache.insert(c, p);
                Some(p)
            }
            ReflectD(d, a, b, c) => {
                let (x1, y1) = cache.get(a)?;
                let (x2, y2) = cache.get(b)?;
                let (x3, y3) = cache.get(c)?;
                let p = (x1 - x3 + x2, y1 - y3 + y2);
                cache.insert(d, p);
                Some(p)
            }
        }
    }

    fn label(&self) -> &str
    {
        use Formula::*;

        match self {
            At(s, ..)       => s,
            From(s, ..)     => s,
            LeftOf(s, ..)   => s,
            RightOf(s, ..)  => s,
            Between(s, ..)  => s,
            ReflectA(s, ..) => s,
            ReflectB(s, ..) => s,
            ReflectC(s, ..) => s,
            ReflectD(s, ..) => s,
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
