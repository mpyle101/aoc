use std::collections::VecDeque;
use std::hash::Hash;

type Deck = VecDeque<usize>;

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
    let (mut d1, mut d2) = load(input);

    while !d1.is_empty() && !d2.is_empty() {
        let c1 = d1.pop_front().unwrap();
        let c2 = d2.pop_front().unwrap();

        assert!(c1 != c2);
        if c1 > c2 {
            d1.push_back(c1);
            d1.push_back(c2);
        } else {
            d2.push_back(c2);
            d2.push_back(c1);
        }
    }

    let cards = if d1.is_empty() { d2 } else { d1 };
    cards.iter()
        .rev()
        .enumerate()
        .map(|(i, &v)| v * (i + 1))
        .sum()
}

fn part_two(input: &str) -> usize
{
    let (mut d1, mut d2) = load(input);

    let winner = play(&mut d1, &mut d2);
    let cards = if winner == Player::One { d1 } else { d2 };
    cards.iter()
        .rev()
        .enumerate()
        .map(|(i, &v)| v * (i + 1))
        .sum()
}

fn load(input: &str) -> (Deck, Deck)
{
    let (s1, s2) = input.split_once("\n\n").unwrap();
    let v1 = s1.lines()
        .skip(1)
        .flat_map(|s| s.parse::<usize>())
        .collect();

    let v2 = s2.lines()
        .skip(1)
        .flat_map(|s| s.parse::<usize>())
        .collect();

    (v1, v2)
}

fn play(d1: &mut Deck, d2: &mut Deck) -> Player
{
    let mut rounds = Vec::new();

    loop {
        let round = Round (hash(d1), hash(d2));

        if rounds.contains(&round) {
            return Player::One;
        } else {
            rounds.push(round);

            let c1 = d1.pop_front().unwrap();
            let c2 = d2.pop_front().unwrap();

            let round_winner = if d1.len() >= c1 && d2.len() >= c2 {
                let mut d1 = d1.iter().take(c1).cloned().collect();
                let mut d2 = d2.iter().take(c2).cloned().collect();
                play(&mut d1, &mut d2)
            } else if c1 > c2 {
                Player::One
            } else {
                Player::Two
            };

            if round_winner == Player::One {
                d1.push_back(c1);
                d1.push_back(c2);
            } else {
                d2.push_back(c2);
                d2.push_back(c1);
            }

            if d1.is_empty() {
                return Player::Two;
            } else if d2.is_empty() {
                return Player::One;
            }
        }
    }
}

fn hash<T: Hash>(t: &T) -> u64
{
    use std::hash::{DefaultHasher, Hasher};

    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}


#[derive(Debug, Eq, PartialEq)]
enum Player {
    One,
    Two,
}

#[derive(Eq, PartialEq)]
struct Round (u64, u64);


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 35818);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 34771);
    }

    #[test]
    fn example_part_one()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_one(input), 306);
    }

    #[test]
    fn example_part_two()
    {
        let input = include_str!("../example.txt");
        assert_eq!(part_two(input), 291);
    }
}
