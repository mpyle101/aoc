use rustc_hash::FxHashSet;

type Nodes = FxHashSet<(i32, i32)>;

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
    let mut infected = load(input);

    // North, East, South, West
    // Left  = if facing == 0 { 3 } else { facing - 1 }
    // Right = (facing + 1) % 4
    let dir = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut facing  = 0;            // north
    let mut carrier = (12, 12);     // middle

    let mut infections = 0;
    (0..10_000).for_each(|_| {
        if infected.contains(&carrier) {
            // Clean and turn right
            infected.remove(&carrier);
            facing = (facing + 1) % 4;
        } else {
            // Infect and turn left
            infected.insert(carrier);
            facing = if facing == 0 { 3 } else { facing - 1 };
            infections += 1
        }
        carrier = (carrier.0 + dir[facing].0, carrier.1 + dir[facing].1)
    });

    infections
}

fn part_two(input: &str) -> usize
{
    use rustc_hash::FxHashMap;
    use State::*;

    let nodes = load(input);

    // North, East, South, West
    // Left  = if facing == 0 { 3 } else { facing - 1 }
    // Right = (facing + 1) % 4
    let dir = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut facing   = 0;            // north
    let mut carrier  = (12, 12);     // middle
    let mut infected = nodes.iter()
        .map(|pt| (*pt, Infected))
        .collect::<FxHashMap<_, _>>();

    let mut infections = 0;
    (0..10_000_000).for_each(|_| {
        match infected.get(&carrier) {
            Some(Flagged) => {
                // Clean and reverse direction
                facing = (facing + 2) % 4;
                infected.remove(&carrier);
            },
            Some(Weakened) => {
                // Infect and keep going
                infected.insert(carrier, Infected);
                infections += 1;
            },
            Some(Infected) => {
                // Flag for cleaning and turn right
                facing = (facing + 1) % 4;
                infected.insert(carrier, Flagged);
            },
            None => {
                // Weaken and turn left
                infected.insert(carrier, Weakened);
                facing = if facing == 0 { 3 } else { facing - 1 };
            }
        }
        carrier = (carrier.0 + dir[facing].0, carrier.1 + dir[facing].1)
    });

    infections
}

fn load(input: &str) -> Nodes
{
    input.lines().enumerate()
        .flat_map(|(y, s)| {
            s.chars()
                .enumerate()
                .filter_map(move |(x, c)|
                    if c == '#' {
                        Some((x as i32, y as i32))
                    } else {
                        None
                    })
        })
        .collect()
}

#[derive(Clone, Copy)]
enum State {
    Flagged,
    Infected,
    Weakened,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 5575);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 2511991);
    }
}
