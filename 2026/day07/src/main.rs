use rustc_hash::{FxHashMap, FxHashSet};

const EPSILON: f64 = 1e-9;

type Coefs = FxHashMap<usize, f64>;
type Columns = FxHashSet<usize>;
type Indicies<'a> = FxHashMap<&'a str, usize>;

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
    let (constraints, indicies) = load(input);
    let (mut rows, mut cols) = build_rows(&constraints, &indicies);

    let target = indicies.get("SHOVEL").unwrap();
    let (x, y) = solve(&mut rows, &mut cols, *target).unwrap();

    (x as i32, y as i32)
}

fn part_two(input: &str) -> (i32, i32)
{
    let (constraints, indicies) = load(input);
    let (mut rows, mut cols) = build_rows(&constraints, &indicies);

    let target = indicies.get("X").unwrap();
    let (x, y) = solve(&mut rows, &mut cols, *target).unwrap();

    (x as i32, y as i32)
}

fn load(input: &str) -> (Vec<Constraint<'_>>, Indicies<'_>)
{
    use Constraint::*;

    let mut m = Indicies::default();

    let contraints = input.lines()
        .map(|line| {
            let mut iter = line.split(' ');

            let a = iter.next().unwrap();
            let n = m.len();
            m.entry(a).or_insert(n);

            iter.next();    // is

            let s = iter.next().unwrap();
            if s == "at" {
                let (sx, sy) = iter.next().unwrap().split_once(',').unwrap();
                let x = sx.parse::<f64>().unwrap();
                let y = sy.parse::<f64>().unwrap();

                Fixed(a, x, y)
            } else if s == "between" {
                let b = iter.next().unwrap();
                let n = m.len();
                m.entry(b).or_insert(n);

                iter.next(); // and

                let c = iter.next().unwrap();
                let n = m.len();
                m.entry(c).or_insert(n);

                Midpoint(a, b, c)
            } else {
                let (sx, sy) = s.split_once(',').unwrap();
                let dx = sx.parse::<f64>().unwrap();
                let dy = sy.parse::<f64>().unwrap();

                iter.next(); // from

                let b = iter.next().unwrap();
                let n = m.len();
                m.entry(b).or_insert(n);

                Offset(b, a, dx, dy)
            }
        })
        .collect();

    (contraints, m)
}

fn build_rows<'a>(
    constraints: &[Constraint<'a>],
    indicies: &Indicies
) -> (Vec<Row>, Vec<Columns>)
{
    use Constraint::*;

    let mut rows = vec![];
    let mut cols = vec![Columns::default(); indicies.len()];

    for (r, constraint) in constraints.iter().enumerate() {
        match constraint {
            Fixed(a, x, y) => {
                // x = 10, y = 5
                let a = indicies.get(a).unwrap();

                cols[*a].insert(r);
                rows.push(Row {
                    coef: Coefs::from_iter([(*a, 1.0)]),
                    x: *x,
                    y: *y,
                });
            }
            Offset(a, b, dx, dy) => {
                // bx - ax = dx
                // by - ay = dy
                let a = indicies.get(a).unwrap();
                let b = indicies.get(b).unwrap();

                cols[*a].insert(r);
                cols[*b].insert(r);
                rows.push(Row {
                    coef: Coefs::from_iter([(*a, -1.0), (*b, 1.0)]),
                    x: *dx,
                    y: *dy,
                });
            }
            Midpoint(m, a, b) => {
                // 2 * mx - ax - bx = 0
                // 2 * my - ay - by = 0
                let m = indicies.get(m).unwrap();
                let a = indicies.get(a).unwrap();
                let b = indicies.get(b).unwrap();

                cols[*m].insert(r);
                cols[*a].insert(r);
                cols[*b].insert(r);
                rows.push(Row {
                    coef: Coefs::from_iter([(*m, 2.0), (*a, -1.0), (*b, -1.0)]),
                    x: 0.0,
                    y: 0.0,
                });
            }
        }
    }

    (rows, cols)
}

/**
    Sparse Gaussian elimination, targeting a single variable.

    The goal isn't to solve every variable in the system. We only care about
    finding the value of target. We repeatedly eliminate variables that aren't
    the target. We don't need to back-substitute or solve the remaining variables.
    We only need one equation that directly determines our target.

    'used' tracks equations already selected as pivot rows, while
    'eliminated' tracks variables that have already been eliminated.

    'pivot_col()' chooses the next variable to eliminate, preferring the
    variable appearing in the fewest available equations. This helps
    minimize fill-in (new coefficients introduced during elimination).

    'pivot_row()' chooses an equation containing that variable, preferring
    the largest absolute coefficient for numerical stability.

    Using that equation as the pivot, we eliminate the chosen variable
    from every other equation containing it. This is done by subtracting
    an appropriate multiple of the pivot equation.

    Repeat until no more variables can be eliminated.

    The target variable is deliberately never chosen as a pivot. By leaving
    it until last, we hope to produce an equation containing only the target.
    Once we find one, its value is simply the right-hand side divided by its
    coefficient.
**/

fn pivot_col(
    cols: &[Columns],
    eliminated: &[bool],
    used: &[bool],
    target: usize,
) -> Option<usize>
{
    cols.iter()
        .enumerate()
        .filter(|(c, r)| *c != target && !r.is_empty() && !eliminated[*c])
        .map(|(c, rows)| (c, rows.iter().filter(|&&r| !used[r]).count()))
        .filter(|(_, n)| *n > 0)
        .min_by_key(|(_, n)| *n)
        .map(|(c, _)| c)
}

fn pivot_row(
    rows: &[Row],
    cols: &[Columns],
    used: &[bool],
    col: usize,
) -> Option<usize>
{
    cols[col].iter()
        .filter(|&&r| !used[r])
        .max_by(|&&a, &&b| {
            let va = rows[a].coef.get(&col).unwrap().abs();
            let vb = rows[b].coef.get(&col).unwrap().abs();
            va.total_cmp(&vb)
        })
        .map(|n| *n)
}

fn solve(
    rows: &mut [Row],
    cols: &mut [Columns],
    target: usize,
) -> Option<(f64, f64)>
{
    let mut used_rows  = vec![false; rows.len()];
    let mut eliminated = vec![false; cols.len()];

    for _ in 0..cols.len() {
        let Some(p_col) = pivot_col(cols, &eliminated, &used_rows, target) else {
            break;
        };
        let p_row = pivot_row(&rows, &cols, &used_rows, p_col)?;
        let p_val = *rows[p_row].coef.get(&p_col)?;

        used_rows[p_row]  = true;
        eliminated[p_col] = true;

        let p_x = rows[p_row].x;
        let p_y = rows[p_row].y;
        let p_c = rows[p_row].coef.clone();

        // Only visit rows containing this column.
        let affected = cols[p_col].iter()
            .copied()
            .filter(|r| *r != p_row)
            .collect::<Vec<_>>();

        for i in affected {
            let row  = &mut rows[i];
            let coef = row.coef.get(&p_col)
                .map(|n| *n / p_val)
                .unwrap();

            row.x -= coef * p_x;
            row.y -= coef * p_y;

            for (c, v) in p_c.iter().filter(|(c, _)| **c != p_col) {
                let e = row.coef.entry(*c).or_insert(0.0);
                *e += -coef * v;
                if e.abs() < EPSILON {
                    row.coef.remove(&c);
                    cols[*c].remove(&i);
                } else {
                    cols[*c].insert(i);
                }
            }

            row.coef.remove(&p_col);
            cols[p_col].remove(&i);
        }
    }

    // Find the row with one coefficient.
    let row = *cols[target].iter()
        .find(|&&r| rows[r].coef.len() == 1)?;
    let coef = rows[row].coef[&target];

    Some((
        rows[row].x / coef,
        rows[row].y / coef,
    ))
}

enum Constraint<'a> {
    // a, x, y
    Fixed(&'a str, f64, f64),
    // a, b, x, y
    Offset(&'a str, &'a str, f64, f64),
    // m, a, b
    Midpoint(&'a str, &'a str, &'a str),
}

struct Row {
    pub x: f64,
    pub y: f64,
    pub coef: Coefs,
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
        assert_eq!(part_two(input), (14335, 14975));
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), (10185, 13797));
    }
}
