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
    let tiles = input.as_bytes().to_vec();

    safe_tiles(tiles, 40)
}

fn part_two(input: &str) -> usize
{
    let tiles = input.as_bytes().to_vec();

    safe_tiles(tiles, 400000)
}

fn safe_tiles(mut tiles: Vec<u8>, rows: usize) -> usize
{
    let mut safe = tiles.iter().filter(|&b| *b == b'.').count();
    tiles.insert(0, b'.');
    tiles.push(b'.');

    for _ in 1..rows {
        let mut row = Vec::with_capacity(tiles.len());

        // Add "walls" so the window matching for the next row works.
        row.push(b'.');
        tiles.windows(3)
            .for_each(|arr| row.push(if TRAPPED.contains(&arr) { b'^' } else { b'.' }));
        row.push(b'.');

        // Subtract 2 for the "walls".
        safe += row.iter().filter(|&b| *b == b'.').count() - 2;
        tiles = row;
    }

    safe
}

const TRAPPED: [&[u8]; 4] = [
    b"^^.", b".^^", b"^..", b"..^"
];


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");

        assert_eq!(part_one(input), 1956);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");

        assert_eq!(part_two(input), 19995121);
    }
}