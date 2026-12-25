use std::collections::HashMap;
use pathfinding::prelude::Matrix;

// row, col, pos
type Pos = (usize, usize);
type Rooms = HashMap<char, Room>;
type Tiles = Matrix<char>;
type Paths = Matrix<Option<usize>>;


fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {:?} ({:?})", result, t.elapsed());
}

fn part_one(input: &str) -> usize
{
    let mut rooms = load(input);

    for _ in 0..9 {
        let m = rooms.iter()
            .map(|(c, r)| (*c, recursive_paths(r, &rooms)))
            .collect::<Rooms>();
        rooms = m;
    }

    let t = rooms.get(&'T').unwrap();
    t.path_at((1, 3)).unwrap() - 1
}

fn load(input: &str) -> Rooms
{
    input.split("\n\n\n")
        .map(|s| {
            let v = s.split("\n\n").collect::<Vec<_>>();
            let label = v[0].chars().nth(6).unwrap();

            let s = v[1].replace("\n", "").chars().collect();
            let tiles = Matrix::square_from_vec(s).unwrap();

            let s = v[2].replace("\n", "").chars().collect();
            let mut mat = Matrix::square_from_vec(s).unwrap();
            let [lr, lt, lb, rt, rb, tb] = mundane_paths(&mut mat);

            // TLBR x TLBR
            let paths = Matrix::from_vec(4, 4, vec![
                None, lt, tb, rt,
                lt, None, lb, lr,
                tb, lb, None, rb,
                rt, lr, rb, None,
            ]).unwrap();

            (label, Room { label, tiles, paths })
        })
        .collect()
}

fn mundane_paths(m: &mut Matrix<char>) -> [Option<usize>;6]
{
    let nrows = m.rows;
    let ncols = m.columns;

    let t = (0, ncols / 2);
    let l = (nrows / 2, 0);
    let b = (nrows - 1, ncols / 2);
    let r = (nrows / 2, ncols - 1);

    // [lr, lt, lb, rt, rb, tb]
    let pts = [
        [(l, r), (t, b)],   // left to right   => plug top and bottom
        [(l, t), (r, b)],   // left to top     => plug right and bottom
        [(l, b), (t, r)],   // left to bottom  => plug top and right
        [(r, t), (l, b)],   // right to top    => plug left and bottom
        [(r, b), (l, t)],   // right to bottom => plug left and top
        [(t, b), (l, r)],   // top to bottom   => plug left and right
    ];
    pts.iter()
        .enumerate()
        .fold([None;6], |mut arr, (i, [(start, goal), (a, b)])| {
            m[a] = '#'; m[b] = '#';
            arr[i] = bfs_mundane(m, start, goal);
            m[a] = '.'; m[b] = '.';
            arr
        })
}

fn bfs_mundane(m: &Tiles, start: &Pos, goal: &Pos) -> Option<usize>
{
    use pathfinding::prelude::bfs;

    bfs(
        start,
        |p| m.neighbours(*p, false).filter(|i| m[i] == '.'),
        |p| p == goal
    )
    .map(|v| v.len())
}

fn recursive_paths(room: &Room, rooms: &Rooms) -> Room
{
    let mut paths = Matrix::new_square(4, None);

    let nrows = room.rows();
    let ncols = room.cols();

    let mut goal = vec![(0, 0);ncols];

    let top = 0usize.wrapping_sub(1);
    for row in 0..nrows {
        // left to right
        (0..nrows).enumerate().for_each(|(i, r)| { goal[i] = (r, ncols) });
        let steps = djk_recursive(room, (row, 0), &goal, 1, rooms);
        paths[(1, 3)] = min(paths[(1, 3)], steps);
        paths[(3, 1)] = paths[(1, 3)];

        // left to top
        (0..ncols).enumerate().for_each(|(i, c)| { goal[i] = (top, c) });
        let steps = djk_recursive(room, (row, 0), &goal, 1, rooms);
        paths[(1, 0)] = min(paths[(1, 0)], steps);
        paths[(0, 1)] = paths[(1, 0)];

        // left to bottom
        (0..ncols).enumerate().for_each(|(i, c)| { goal[i] = (nrows, c) });
        let steps = djk_recursive(room, (row, 0), &goal, 1, rooms);
        paths[(1, 2)] = min(paths[(1, 2)], steps);
        paths[(2, 1)] = paths[(1, 2)];

        // right to bottom
        (0..ncols).enumerate().for_each(|(i, c)| { goal[i] = (nrows, c) });
        let steps = djk_recursive(room, (row, ncols - 1), &goal, 3, rooms);
        paths[(3, 2)] = min(paths[(3, 2)], steps);
        paths[(2, 3)] = paths[(3, 2)];
    }

    for col in 0..ncols {
        // top to bottom
        (0..ncols).enumerate().for_each(|(i, c)| { goal[i] = (nrows, c) });
        let steps = djk_recursive(room, (0, col), &goal, 0, rooms);
        paths[(0, 2)] = min(paths[(0, 2)], steps);
        paths[(2, 0)] = paths[(0, 2)];

        // top to right
        (0..nrows).enumerate().for_each(|(i, r)| { goal[i] = (r, ncols) });
        let steps = djk_recursive(room, (0, col), &goal, 0, rooms);
        paths[(0, 3)] = min(paths[(0, 3)], steps);
        paths[(3, 0)] = paths[(0, 3)];
    }

    Room::from(room, paths)
}

fn min(opt_a: Option<usize>, opt_b: Option<usize>) -> Option<usize>
{
    match (opt_a, opt_b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None)    => Some(a),
        (None,    Some(b)) => Some(b),
        (None,    None)    => None,
    }
}

fn djk_recursive(
    room: &Room,
    start: Pos,
    goal: &[Pos],
    dir: usize,
    rooms: &Rooms,
) -> Option<usize>
{
    use pathfinding::prelude::dijkstra;

    dijkstra(
        &(start, dir),
        |(p, dir):  &((usize, usize), usize)| {
            if let Some(c) = room.get_tile(p) {
                let r = rooms.get(c).unwrap();
                r.get_paths(p, *dir)
            } else {
                vec![]
            }
        },
        |(p, _)| goal.contains(p)
    )
    .map(|(_, steps)| steps)
}

#[derive(Debug)]
struct Room {
    label: char,
    paths: Paths,   // TLBR x TLBR
    tiles: Tiles,
}

impl Room {
    fn from(&self, paths: Paths) -> Self
    {
        Room { label: self.label, tiles: self.tiles.clone(), paths }
    }

    fn rows(&self) -> usize
    {
        self.tiles.rows
    }

    fn cols(&self) -> usize
    {
        self.tiles.columns
    }

    fn path_at(&self, p: Pos) -> Option<usize>
    {
        *self.paths.get(p).unwrap()
    }

    fn get_tile(&self, p: &Pos) -> Option<&char>
    {
        self.tiles.get(*p).map(|c| c)
    }

    fn get_paths(&self, (r, c): &Pos, src: usize) -> Vec<((Pos, usize), usize)>
    {
        let mut v = vec![];

        let p = (r.wrapping_sub(1), *c);
        if let Some(d) = self.paths[(src, 0)] {
            v.push(((p, 2), d))
        }

        let p = (*r, c.wrapping_sub(1));
        if let Some(d) = self.paths[(src, 1)] {
            v.push(((p, 3), d))
        }

        let p = (r + 1, *c);
        if let Some(d) = self.paths[(src, 2)] {
            v.push(((p, 0), d))
        }

        let p = (*r, c + 1);
        if let Some(d) = self.paths[(src, 3)] {
            v.push(((p, 1), d))
        }

        v
    }

    #[allow(dead_code)]
    fn print(&self) {
        println!("Room {}", self.label);
        println!();

        self.tiles.iter()
            .for_each(|r| {
                r.iter().for_each(|c| print!("{c}"));
                println!();
            });
        println!();

        self.paths.iter()
            .for_each(|r| {
                r.iter().for_each(|c| {
                    if let Some(n) = c { print!("{:>9}", n) } else { print!("{:>9}", '#') }
                });
                println!();
            });
        println!();
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 1_024_195_337_132_224);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 19_472_200);
    }
}
