#![allow(dead_code)]

fn main()
{
    use std::time::Instant;

    let input = include_str!("../input.txt");

    let t = Instant::now();
    let result = part_one(input);
    println!("Part 1: {} ({:?})", result, t.elapsed());

    let t = Instant::now();
    let result = part_two(input);
    println!("Part 2: {} ({:?})", result, t.elapsed());
}

fn part_one(input: &str) -> usize
{
    let mut salt = input.bytes().collect::<Vec<_>>();
    salt.reserve(10);

    get_keys(&mut salt, 1)
}

fn part_two(input: &str) -> usize
{
    let mut salt = input.bytes().collect::<Vec<_>>();
    salt.reserve(10);

    get_keys(&mut salt, 2017)
}

fn get_keys(salt: &mut Vec<u8>, v: i32) -> usize
{
    let n = salt.len();

    let mut i = 0;
    let mut keys = vec![];
    let mut candidates = vec![];

    while keys.len() < 64 {
        set_key(salt, n, i);
        let m = mash(salt, v);

        // Order is important so we don't use a 5 repeat as a candidate
        // and also a validator for that candidate.
        if let Some(c1) = check_hash(&m, 5) {
            candidates.iter()
                .filter(|(c2, ix)| (i - ix) <= 1000 && c1 == *c2)
                .for_each(|(_, ix)| keys.push(*ix));
        }

        if let Some(c) = check_hash(&m, 3) {
            candidates.push((c, i));
        }

        i += 1;
    }

    keys.sort_unstable();

    keys[63]
}

fn set_key(v: &mut Vec<u8>, n: usize, mut i: usize)
{
    v.resize(n, 0);

    loop {
        v.push(b'0' + (i % 10) as u8);
        i /= 10;
        if i == 0 { break; }
    }

    v[n..].reverse();
}

fn mash(key: &[u8], n: i32) -> [u8;32]
{
    let k = to_ascii_hex(fast_md5::digest(key).into());
    (1..n).fold(k, |k, _| to_ascii_hex(fast_md5::digest(&k).into()))
}

fn check_hash(hash: &[u8;32], i: usize) -> Option<u8>
{
    for w in hash.windows(i) {
        if w[1..].iter().all(|v| *v == w[0]) {
            return Some(w[0])
        }
    }

    None
}

fn to_ascii_hex(input: [u8; 16]) -> [u8; 32]
{
    let mut buf = [0u8; 32];

    for (i, byte) in input.iter().enumerate() {
        buf[i * 2]     = b"0123456789abcdef"[(byte >> 4) as usize];
        buf[i * 2 + 1] = b"0123456789abcdef"[(byte & 0x0f) as usize];
    }

    buf
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 15035);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 19968);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 22728);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 22551);
    }
}