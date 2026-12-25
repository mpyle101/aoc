use std::collections::HashMap;
use pathfinding::prelude::Matrix;

type Pos = (usize, usize);
type Rooms = HashMap<char, Room>;
type Tiles = Matrix<char>;
type Paths = Matrix<Option<usize>>;

const T: usize = 0;
const L: usize = 1;
const B: usize = 2;
const R: usize = 3;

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
    t.path_at((L, R)).unwrap() - 1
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

    let top = 0usize.wrapping_sub(1);
    let top    = (0..ncols).map(|c| (top, c)).collect::<Vec<_>>();
    let right  = (0..nrows).map(|r| (r, ncols)).collect::<Vec<_>>();
    let bottom = (0..ncols).map(|c| (nrows, c)).collect::<Vec<_>>();

    for row in 0..nrows {
        // left to right
        let steps = djk_recursive(room, (row, 0), &right, 1, rooms);
        paths[(L, R)] = min(paths[(L, R)], steps);
        paths[(R, L)] = paths[(L, R)];

        // left to top
        let steps = djk_recursive(room, (row, 0), &top, 1, rooms);
        paths[(L, T)] = min(paths[(L, T)], steps);
        paths[(T, L)] = paths[(L, T)];

        // left to bottom
        let steps = djk_recursive(room, (row, 0), &bottom, 1, rooms);
        paths[(L, B)] = min(paths[(L, B)], steps);
        paths[(B, L)] = paths[(L, B)];

        // right to bottom
        let steps = djk_recursive(room, (row, ncols - 1), &bottom, 3, rooms);
        paths[(R, B)] = min(paths[(R, B)], steps);
        paths[(B, R)] = paths[(R, B)];
    }

    for col in 0..ncols {
        // top to bottom
        let steps = djk_recursive(room, (0, col), &bottom, 0, rooms);
        paths[(T, B)] = min(paths[(T, B)], steps);
        paths[(B, T)] = paths[(T, B)];

        // top to right
        let steps = djk_recursive(room, (0, col), &right, 0, rooms);
        paths[(T, R)] = min(paths[(T, R)], steps);
        paths[(R, T)] = paths[(T, R)];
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
        |(p, dir)| {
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
        if let Some(d) = self.paths[(src, T)] {
            v.push(((p, B), d))
        }

        let p = (*r, c.wrapping_sub(1));
        if let Some(d) = self.paths[(src, L)] {
            v.push(((p, R), d))
        }

        let p = (r + 1, *c);
        if let Some(d) = self.paths[(src, B)] {
            v.push(((p, T), d))
        }

        let p = (*r, c + 1);
        if let Some(d) = self.paths[(src, R)] {
            v.push(((p, L), d))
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
                    if let Some(n) = c {
                        print!("{:>9}", n)
                    } else {
                        print!("{:>9}", '#')
                    }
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
