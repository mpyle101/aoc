use pathfinding::matrix::Matrix;

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());
}

fn part_one(input: &str) -> i32
{
    let mut m = load(input);
    let mut steps = 0;
    let mut moved = true;

    while moved {
        steps += 1;
        (m, moved) = step(&m);
    }

    steps
}

fn load(input: &str) -> Matrix<u8>
{
    Matrix::from_rows(input.lines().map(|l| l.bytes())).unwrap()
}

fn step(m: &Matrix<u8>) -> (Matrix<u8>, bool)
{
    let nrows = m.rows;
    let ncols = m.columns;

    let mut moved = false;

    let mut m1 = m.clone();
    m.items()
        .filter(|(_, c)| **c == b'>')
        .map(|(p, _)| (p, (p.0, (p.1 + 1) % ncols)))
        .filter(|(_, p)| m[p] == b'.')
        .for_each(|(p1, p2)| {
            (m1[p1], m1[p2]) = (b'.', b'>');
            moved = true;
        });

    let mut m2 = m1.clone();
    m1.items()
        .filter(|(_, c)| **c == b'v')
        .map(|(p, _)| (p, ((p.0 + 1) % nrows, p.1)))
        .filter(|(_, p)| m1[p] == b'.')
        .for_each(|(p1, p2)| {
            (m2[p1], m2[p2]) = (b'.', b'v');
            moved = true;
        });

    (m2, moved)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 568);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 58);
    }
}