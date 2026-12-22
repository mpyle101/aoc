use std::collections::HashMap;

type Ranges = HashMap<(Option<i64>, Option<i64>), Range>;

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

fn part_one(input: &str) -> i64
{
    load(input).iter().fold(2026, |acc, rule| rule.eval(acc))
}

fn part_two(input: &str) -> i64
{
    let mut ranges = vec![Range { hi: None, lo: None, n: 1 }];

    for rule in load(input) {
        let mut m = Ranges::new();
        for r in ranges {
            if rule.cmp.is_some() {
                let (mut r1, mut r2) = r.split(&rule);
                r1.n = 0; r2.n = 0;
                insert(r1, r.n, &mut m);
                insert(r2, r.n, &mut m);
            } else {
                let mut r1 = r.shift(&rule); r1.n = 0;
                insert(r1, r.n, &mut m);
            }
        }

        ranges = m.values().cloned().collect();
    }

    ranges.iter()
        .filter(|r| r.lo.is_none() || r.lo <= Some(2026))
        .filter(|r| r.hi.is_none() || r.hi >= Some(2026))
        .map(|r| r.n)
        .sum()
}

fn load(input: &str) -> Vec<Rule>
{
    input.lines()
        .map(|line| {
            let v = line.split(' ').collect::<Vec<_>>();

            let (op, x) = if v[2] == "acc" {
                ('+', v[4].parse::<i64>().unwrap())
            } else {
                ('-', v[2].parse::<i64>().unwrap())
            };
            let (cmp, y) = if v.len() == 9 {
                let c = v[7].chars().nth(0).unwrap();
                (Some(c), v[8].parse::<i64>().unwrap())
            } else {
                (None, 0)
            };

            Rule { x, y, op, cmp }
        })
        .collect()
}

fn insert(r: Range, n: i64, ranges: &mut Ranges)
{
    match (r.hi, r.lo) {
        (Some(hi), Some(lo)) if lo > hi => {}
        _ => { ranges.entry((r.lo, r.hi)).or_insert(r).n += n; }
    }
}

fn max(a: Option<i64>, b: i64) -> Option<i64>
{
    if let Some(n) = a { Some(b.max(n)) } else { Some(b) }
}

fn min(a: Option<i64>, b: i64) -> Option<i64>
{
    if let Some(n) = a { Some(b.min(n)) } else { Some(b) }
}

struct Rule {
    pub x: i64,
    pub y: i64,
    pub op: char,
    pub cmp: Option<char>,
}

impl Rule {
    fn eval(&self, acc: i64) -> i64
    {
        match self.cmp {
            Some('<') if acc >= self.y => return acc,
            Some('>') if acc <= self.y => return acc,
            _ => {}
        }

        if self.op == '-' { self.x - acc } else { self.x + acc }
    }
}

#[derive(Clone, Debug)]
struct Range {
    pub n: i64,
    hi: Option<i64>,
    lo: Option<i64>,
}

impl Range {
    fn shift(&self, rule: &Rule) -> Range
    {
        let n = self.n;
        let x = rule.x;
        let flip = rule.op == '-';

        // acc + x shifts a range; x - acc mirrors it, swapping the ends.
        let (lo, hi) = match (self.hi, self.lo) {
            (Some(hi), Some(lo)) if flip => (Some(x - hi), Some(x - lo)),
            (Some(hi), Some(lo))         => (Some(lo + x), Some(hi + x)),
            (Some(hi), None)     if flip => (Some(x - hi), None),
            (Some(hi), None)             => (None, Some(hi + x)),
            (None,     Some(lo)) if flip => (None, Some(x - lo)),
            (None,     Some(lo))         => (Some(lo + x), None),
            (None,     None)             => (None, None)
        };

        Range { hi, lo, n}
    }

    fn split(&self, rule: &Rule) -> (Range, Range)
    {
        match (rule.cmp, rule.y) {
            (Some('<'), y) => {
                let r1 = Range { lo: self.lo, hi: min(self.hi, y - 1), n: self.n };
                let r2 = Range { lo: max(self.lo, y), hi: self.hi, n: self.n };
                (r1.shift(rule), r2)
            }
            (Some('>'), y) => {
                let r1 = Range { lo: max(self.lo, y + 1), hi: self.hi, n: self.n };
                let r2 = Range { lo: self.lo, hi: min(self.hi, y), n: self.n };
                (r1.shift(rule), r2)
            }
            _ => unreachable!()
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
        assert_eq!(part_one(input), 1997740);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 217035305109676);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 3545);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 40);
    }
}
