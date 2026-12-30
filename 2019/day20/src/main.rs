use std::cmp::max;
use rustc_hash::{FxHashMap, FxHashSet};

type Loc = (i32, i32);
type Pos = ((i32, i32), i32);   // x, y, z
type Gates = Vec<((Loc, Loc, i32), [char;2])>;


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

fn part_one(input: &str) -> usize
{
    use pathfinding::prelude::bfs;

    let maze = load(input);
    let path = bfs(
        &maze.aa,
        |p| maze.successors(p, false),
        |&p| p == maze.zz
    ).unwrap();

    path.len() - 1
}

fn part_two(input: &str) -> usize
{
    use pathfinding::prelude::bfs;

    let maze = load(input);
    let path = bfs(
        &maze.aa,
        |p| maze.successors(p, true),
        |&p| p == maze.zz
    ).unwrap();

    path.len() - 1
}

fn load(maze: &str) -> Maze
{
    let mut gates = Vec::new();
    let mut doors = FxHashMap::default();
    let mut walls = FxHashSet::default();

    let mut max_y = 0;
    maze.lines().enumerate().for_each(|(y, _)| max_y = y as i32);

    let mut max_x = 0;
    for (y, line) in maze.lines().enumerate() {
        let mut prev = ['*', '*'];
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => { walls.insert((x as i32, y as i32)); },
                ' '|'.'|'*' => {},
                _ => {  walls.insert((x as i32, y as i32));
                        make_gate(x as i32, y as i32, max_x, max_y, c, &prev, &walls, &mut doors, &mut gates); },
            };
            prev[0] = prev[1];
            prev[1] = c;
            max_x = max(max_x, x as i32);
        }
    }

    let mut portals_by_name: FxHashMap<[char;2], Portal> = FxHashMap::default();
    gates.iter().for_each(|&(pos, name)| {
        if let Some(portal) = portals_by_name.get_mut(&name) {
            portal.gate2 = pos;
        } else {
            portals_by_name.insert(name, Portal { gate1: pos, gate2: ((0, 0), (0, 0), 0) });
        }
    });

    let aa = portals_by_name.remove(&['A','A']).unwrap().gate1.1;
    let zz = portals_by_name.remove(&['Z','Z']).unwrap().gate1.1;
    let portals: FxHashMap<_,_> = portals_by_name.iter()
        .flat_map(|(_, p)| vec![
            (p.gate1.0, (p.gate2.1, p.gate1.2)), (p.gate2.0, (p.gate1.1, p.gate2.2))
        ])
        .collect();

    Maze { aa: (aa, 0), zz: (zz, 0), walls, portals }
}

#[allow(clippy::too_many_arguments)]
fn make_gate(
    x: i32,
    y: i32,
    m: i32,
    n: i32,
    c: char,
    prev: &[char;2],
    walls: &FxHashSet<(i32, i32)>,
    doors: &mut FxHashMap<i32, char>,
    gates: &mut Gates,
) {
    match prev {
        [_, ' '] => if let Some(g) = doors.remove(&x) {
                        if walls.contains(&(x - 1, y - 2)) {
                            let z = if y == n { -1 } else { 1 };
                            gates.push((((x, y - 1), (x, y - 2), z), [g, c]))
                        } else {
                            let z = if y > 1 { 1 } else { -1 };
                            gates.push((((x, y), (x, y + 1), z), [g, c]))
                        }
                    } else {
                        doors.insert(x, c);
                    },
        [_, '*'] => {},
        [_, '.'] => (),
        ['.', d] => { let z = if x < m { 1 } else { -1 };
                      gates.push((((x - 1, y), (x - 2, y), z), [*d, c]));
                    },
        [' ', d] => { doors.remove(&(x - 1));
                      gates.push((((x, y), (x + 1, y), 1), [*d, c]));
                    },
        ['*', d] => { doors.remove(&(x - 1));
                      gates.push((((x, y), (x + 1, y), -1), [*d, c]));
                    }
        [a , b]  => panic!("Bad gate: {} {}", a, b)
    }
}

#[derive(Clone, Copy, Debug)]
struct Portal {
    gate1: (Loc, Loc, i32),
    gate2: (Loc, Loc, i32),
}

struct Maze {
    aa: Pos,
    zz: Pos,
    walls: FxHashSet<(i32, i32)>,
    portals: FxHashMap<Loc, (Loc, i32)>,
}

impl Maze {
    fn successors(&self, pt: &Pos, recurse: bool) -> Vec<Pos>
    {
        let p = pt.0;
        let adjacent = [
            (p.0, p.1 - 1), // above
            (p.0, p.1 + 1), // below
            (p.0 - 1, p.1), // before
            (p.0 + 1, p.1), // after
        ];

        adjacent.iter().fold(vec![], |mut v, pos| {
            if let Some(exit) = self.portals.get(pos) {
                if recurse {
                    if pt.1 > 0 || exit.1 == 1 {
                        v.push((exit.0, pt.1 + exit.1))
                    }
                } else {
                    v.push((exit.0, pt.1))
                }
            } else if !self.walls.contains(pos) {
                v.push((*pos, pt.1))
            };
            v
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 548);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 6452);
    }

    #[test]
    fn example1_part_one()
    {
        let input = include_str!("../example1.txt");
        assert_eq!(part_one(input), 23);
    }

    #[test]
    fn example2_part_one()
    {
        let input = include_str!("../example2.txt");
        assert_eq!(part_one(input), 58);
    }

    #[test]
    fn example3_part_two()
    {
        let input = include_str!("../example3.txt");
        assert_eq!(part_two(input), 396);
    }
}
