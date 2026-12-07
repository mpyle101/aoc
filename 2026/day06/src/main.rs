use std::collections::HashMap;
use pathfinding::prelude::Matrix;

type Nodes  = HashMap<i32, Vec<i32>>;
type Square = Matrix<i32>;

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {result} ({:?})", t.elapsed());

    let t = Instant::now();
    let (x, y) = part_two(input);
    println!("Part 2: ({x}, {y}) ({:?})", t.elapsed());
}

fn part_one(input: &str) -> i32
{
    use pathfinding::prelude::bfs;

    let nodes = load(input);

    let corners: Vec<_> = nodes.iter()
        .filter(|(_, v)| v.len() == 2)
        .collect();

    let start = corners[0].0;
    let goal = *corners[1].0;
    let p1 = bfs(start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();

    let goal = *corners[2].0;
    let p2 = bfs(start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();

    let goal = *corners[3].0;
    let p3 = bfs(start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();

    let p4;
    if p1.len() == p2.len() {
        let start = corners[3].0;
        let goal = *corners[1].0;
        p4 = bfs(start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();
    } else {
        let start = corners[1].0;
        let goal = *corners[2].0;
        p4 = bfs(start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();
    }

    let start = p4[p4.len() / 2];

    let c1 = *p1.last().unwrap();
    let c2 = *p2.last().unwrap();
    let c3 = *p3.last().unwrap();
    let c4 = *p4.last().unwrap();

    let mut res = vec![];
    if p4.len() == p1.len() && c4 != c1 {
        let goal = p1[p1.len() / 2];
        res = bfs(&start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();
    } else if p4.len() == p2.len() && c4 != c2 {
        let goal = p2[p2.len() / 2];
        res = bfs(&start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();
    } else if p4.len() == p3.len() && c4 != c3 {
        let goal = p3[p3.len() / 2];
        res = bfs(&start, |n| nodes.get(n).unwrap().clone(), |n| *n == goal).unwrap();
    }

    res[res.len() / 2]
}

fn part_two(input: &str) -> (i32, i32)
{
    use pathfinding::prelude::bfs;

    let nodes = load(input);

    let corner_ids: Vec<_> = nodes.iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(id, _)| id)
        .collect();

    // The two shortest paths get us the x and y axis ids.
    let start = corner_ids[0];
    let mut paths: Vec<_> = corner_ids.iter()
        .skip(1)
        .flat_map(|goal| bfs(start, |n| nodes.get(n).unwrap().clone(), |n| n == *goal))
        .collect();
    paths.sort_by(|a, b| a.len().cmp(&b.len()));

    let n = paths[0].len();

    let a = corner_ids[0];
    let b = paths[0].pop().unwrap();
    let c = paths[1].pop().unwrap();
    let d = paths[2].pop().unwrap();

    let mut mat = Matrix::new_square(n + 1, 0);
    mat[(0, 0)] = *a;
    mat[(n, 0)] = b;
    mat[(0, n)] = c;
    mat[(n, n)] = d;

    for m in transforms(mat) {
        let a = m[(0, 0)];
        let b = m[(n, 0)];
        let c = m[(0, n)];

        // Coords of 2026 if a is the origin.
        let (xv, yv) = coords(2026, &nodes, a, b, c, n as i32);

        // Coords of 1 if a is the origin.
        let (x1, y1)   = coords(1, &nodes, a, b, c, n as i32);
        let (dx1, dy1) = (47 - x1, 30 - y1);

        // Coords of 2 if a is the origin.
        let (x2, y2)   = coords(2, &nodes, a, b, c, n as i32);
        let (dx2, dy2) = (29 - x2, 59 - y2);

        // Coords of 3 if a is the origin.
        let (x3, y3)   = coords(3, &nodes, a, b, c, n as i32);
        let (dx3, dy3) = (56 - x3, 35 - y3);

        if dx1 == dx2 && dy1 == dy2 && dx2 == dx3 && dy2 == dy3 {
            return (xv + dx1, yv + dy1)
        }
    }

    (0, 0)
}

fn load(input: &str) -> HashMap<i32, Vec<i32>>
{
    input.lines()
        .fold(HashMap::new(), |mut m, l| {
            let (s1, s2) = l.split_once('-').unwrap();
            let n1 = s1.parse::<i32>().unwrap();

            s2.split(',')
                .flat_map(|s| s.parse::<i32>())
                .for_each(|n2| {
                    m.entry(n1).or_insert(vec![]).push(n2);
                    m.entry(n2).or_insert(vec![]).push(n1);
                });

            m
        })
}

fn coords(v: i32, nodes: &Nodes, a: i32, b: i32, c: i32, n: i32) -> (i32, i32)
{
    use pathfinding::prelude::bfs;

    let da = (bfs(&a, |n| nodes.get(n).unwrap().clone(), |n| *n == v).unwrap().len() - 1) as i32;
    let db = (bfs(&b, |n| nodes.get(n).unwrap().clone(), |n| *n == v).unwrap().len() - 1) as i32;
    let dc = (bfs(&c, |n| nodes.get(n).unwrap().clone(), |n| *n == v).unwrap().len() - 1) as i32;

    // Coords of v if a is the origin.
    let x = (da - db + n) / 2;
    let y = (da - dc + n) / 2;

    (x, y)
}

fn transforms(m: Square) -> [Square;8]
{
    let lr = m.flipped_lr();
    [
        m.clone(),
        m.rotated_cw(1),
        m.rotated_cw(2),
        m.rotated_cw(3),
        lr.clone(),
        lr.rotated_cw(1),
        lr.rotated_cw(2),
        lr.rotated_cw(3),
    ]
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 1631);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), (33, 50));
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 6);
    }
}
