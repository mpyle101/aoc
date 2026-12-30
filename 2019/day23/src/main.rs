use std::collections::HashMap;
use vm::Vm;

type Network = HashMap<i64, Vm>;
type Packets = HashMap<i64, Vec<(i64, i64)>>;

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

fn part_one(input: &str) -> i64
{
    let mut network = load(input);

    let mut packets = HashMap::new();
    loop {
        for vm in network.values_mut() {
            vm.cont().unwrap();
            if let Some(nic) = vm.read() {
                let x = vm.read().unwrap();
                let y = vm.read().unwrap();
                if nic == 255 {
                    return y
                }
                packets.entry(nic).or_insert_with(Vec::new).push((x, y));
            }
        };
        process_packets(&mut packets, &mut network);
    }
}

fn part_two(input: &str) -> i64
{
    let mut network = load(input);

    let mut nat = (0, 0);
    let mut last_y = -1;
    let mut packets = HashMap::new();
    loop {
        for vm in network.values_mut() {
            vm.cont().unwrap();
            if let Some(nic) = vm.read() {
                let x = vm.read().unwrap();
                let y = vm.read().unwrap();
                if nic == 255 {
                    nat = (x, y);
                } else {
                    packets.entry(nic).or_insert_with(Vec::new).push((x, y));
                }
            }
        };
        if packets.is_empty() {
            if last_y == nat.1 {
                return last_y
            } else {
                last_y = nat.1
            }

            let vm = network.get_mut(&0).unwrap();
            vm.write(nat.0);
            vm.write(nat.1);
        }
        process_packets(&mut packets, &mut network);
    }
}

fn load(input: &str) -> Network
{
    (0..50)
        .map(|n| (n, Vm::new(input).unwrap()))
        .map(|(n, mut vm)| {
            vm.exec().unwrap();
            vm.write(n);
            (n, vm)
        })
        .collect()
}

fn process_packets(packets: &mut Packets, network: &mut Network)
{
    network.iter_mut().for_each(|(nic, vm)| {
        match packets.remove(nic) {
            Some(v) => v.iter().for_each(|&(x, y)| {
                vm.write(x);
                vm.write(y);
            }),
            None => vm.write(-1),
        }
    });
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_part_one()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_one(input), 21160);
    }

    #[test]
    fn input_part_two()
    {
        let input = include_str!("../input.txt");
        assert_eq!(part_two(input), 14327);
    }
}
