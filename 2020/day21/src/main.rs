use std::collections::{HashMap, HashSet};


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
    let recipes = load(input);
    let allergens = find_allergens(&recipes);

    recipes.iter()
        .map(|r| r.ingredients.iter().filter(|&e| !allergens.contains_key(e)).count())
        .sum()
}

fn part_two(input: &str) -> String
{
    let recipes = load(input);
    let allergens = find_allergens(&recipes);


    let mut values: Vec<_> = allergens.iter().map(|(&k, &v)| (v, k)).collect();
    values.sort_unstable();
    values.iter().map(|(_, k)| *k).collect::<Vec<_>>().join(",")
}

fn load(input: &str) -> Vec<Recipe<'_>>
{
    input.lines()
        .map(|s| s[..s.len()-1].split(" (contains ").collect::<Vec<_>>())
        .map(|v| {
            let allergens: Vec<_> = v[1].split(", ").collect();
            let ingredients: Vec<_> = v[0].split(' ').collect();

            Recipe { allergens, ingredients }
        })
        .collect()
}

fn find_allergens<'a>(recipes: &'a [Recipe]) -> HashMap<&'a str, &'a str>
{
    let mut allergens: HashMap<&str, HashSet<&str>> = HashMap::new();

    for r in recipes {
        let i = r.ingredients.iter().copied().collect::<HashSet<_>>();
        for a in r.allergens.iter() {
            let s = allergens.entry(a).or_insert(i.clone());
            *s = &*s & &i;
        }
    }

    let mut found: HashMap<&str, &str> = HashMap::new();

    while !allergens.is_empty() {
        let mut remove = Vec::new();
        let mut insert = Vec::new();

        for (&k, v) in allergens.iter() {
            if v.len() == 1 {
                found.insert(v.iter().next().unwrap(), k);
                remove.push(k);
            } else {
                let l = v.iter()
                    .filter(|e| !found.contains_key(*e))
                    .copied()
                    .collect::<HashSet<_>>();
                insert.push((k, l));
            }
        }

        remove.iter().for_each(|k| { allergens.remove(k); });
        insert.iter().for_each(|(k, v)| { allergens.insert(k, v.clone()); });
    }

    found
}

#[derive(Debug)]
struct Recipe<'a> {
    allergens: Vec<&'a str>,
    ingredients: Vec<&'a str>,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 2125);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), "phc,spnd,zmsdzh,pdt,fqqcnm,lsgqf,rjc,lzvh");
    }
}
