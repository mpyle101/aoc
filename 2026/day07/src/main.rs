#![allow(dead_code)]
use std::collections::HashMap;
use nalgebra::{DMatrix, DVector};

type Matricies = (DMatrix<f32>, DVector<f32>);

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
    let constraints = load(input);
    let indicies = assign_indicies(&constraints);
    let ((ax, bx), (ay, by)) = build_matricies(&constraints, &indicies);

    let sol_x = ax.svd(true, true).solve(&bx, 1e-10).unwrap();
    let sol_y = ay.svd(true, true).solve(&by, 1e-10).unwrap();

    let i = indicies.get("SHOVEL").unwrap();
    let x = sol_x[*i];
    let y = sol_y[*i];

    (x as i32, y as i32)
}

fn part_two(input: &str) -> (i32, i32)
{
    let constraints = load(input);
    let indicies = assign_indicies(&constraints);
    let ((ax, bx), (ay, by)) = build_matricies(&constraints, &indicies);

    let sol_x = ax.svd(true, true).solve(&bx, 1e-10).unwrap();
    let sol_y = ay.svd(true, true).solve(&by, 1e-10).unwrap();

    let i = indicies.get("X").unwrap();
    let x = sol_x[*i];
    let y = sol_y[*i];

    (x as i32, y as i32)
}

fn load(input: &str) -> Vec<Constraint<'_>>
{
    use Constraint::*;

    input.lines()
        .map(|line| {
            let mut iter = line.split(' ');
            let a = iter.next().unwrap();
            iter.next();    // is
            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<f32>().unwrap();
                let y = sy.parse::<f32>().unwrap();
                Fixed(a, x, y)
            } else if s == "between" {
                let b = iter.next().unwrap();
                iter.next(); // and
                let c = iter.next().unwrap();
                Midpoint(a, b, c)
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<f32>().unwrap();
                let dy = sy.parse::<f32>().unwrap();
                iter.next(); // from
                let b = iter.next().unwrap();
                Offset(b, a, dx, dy)
            }
        })
        .collect()
}

fn assign_indicies<'a>(constraints: &[Constraint<'a>]) -> HashMap<&'a str, usize>
{
    use Constraint::*;

    let mut m = HashMap::new();
    for c in constraints {
        match c {
            Fixed(a, ..) => {
                let i = m.len();
                let _ = *m.entry(*a).or_insert(i);
            }
            Offset(a, b, ..) => {
                let i = m.len();
                let _ = *m.entry(*a).or_insert(i);
                let i = m.len();
                let _ = *m.entry(*b).or_insert(i);
            }
            Midpoint(a, b, c) => {
                let i = m.len();
                let _ = *m.entry(*a).or_insert(i);
                let i = m.len();
                let _ = *m.entry(*b).or_insert(i);
                let i = m.len();
                let _ = *m.entry(*c).or_insert(i);
            }
        }
    }

    m
}

fn build_matricies<'a>(
    constraints: &[Constraint<'a>],
    indicies: &HashMap<&str, usize>
) -> (Matricies, Matricies)
{
    use Constraint::*;

    let mut ax = DMatrix::<f32>::zeros(constraints.len(), indicies.len());
    let mut ay = DMatrix::<f32>::zeros(constraints.len(), indicies.len());

    let mut bx = DVector::<f32>::zeros(constraints.len());
    let mut by = DVector::<f32>::zeros(constraints.len());

    for (r, constraint) in constraints.iter().enumerate() {
        match constraint {
            Fixed(a, x, y) => {
                // x = 10, y = 5
                let a = indicies.get(a).unwrap();
                ax[(r, *a)] = 1.0;
                bx[r] = *x;
                ay[(r, *a)] = 1.0;
                by[r] = *y;
            }
            Offset(a, b, dx, dy) => {
                // bx - ax = dx
                // by - ay = dy
                let a = indicies.get(a).unwrap();
                let b = indicies.get(b).unwrap();

                ax[(r, *b)] = 1.0;
                ax[(r, *a)] = -1.0;
                bx[r] = *dx;

                ay[(r, *b)] = 1.0;
                ay[(r, *a)] = -1.0;
                by[r] = *dy;
            }
            Midpoint(m, b, c) => {
                // 2 * mx - ax - bx = 0
                // 2 * my - ay - by = 0
                let m = indicies.get(m).unwrap();
                let b = indicies.get(b).unwrap();
                let c = indicies.get(c).unwrap();

                ax[(r, *m)] = 2.0;
                ax[(r, *b)] = -1.0;
                ax[(r, *c)] = -1.0;
                bx[r] = 0.0;

                ay[(r, *m)] = 2.0;
                ay[(r, *b)] = -1.0;
                ay[(r, *c)] = -1.0;
                by[r] = 0.0;
            }
        }
    }

    ((ax, bx), (ay, by))
}

enum Constraint<'a> {
    // a, x, y
    Fixed(&'a str, f32, f32),
    // a, b, x, y
    Offset(&'a str, &'a str, f32, f32),
    // m, a, b
    Midpoint(&'a str, &'a str, &'a str),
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
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), (14335, 14975));
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), (10185, 13797));
    }
}
