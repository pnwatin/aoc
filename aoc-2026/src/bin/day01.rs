use std::{cmp::Reverse, collections::HashMap};

utils::solution!(1);

fn top_frequency_ids_product<const N: usize, K: Ord>(input: &str, rank: impl Fn(u32) -> K) -> u32 {
    if N == 0 {
        return 0;
    }

    let mut map = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u32>().expect("invalid id");

        *map.entry(id).or_default() += 1;
    }

    let mut slots = [None; N];

    for (id, freq) in map {
        let worst = slots
            .iter_mut()
            .min_by_key(|slot| slot.map(|(_, freq)| rank(freq)))
            .unwrap();

        if worst.is_none_or(|slot| rank(slot.1) < rank(freq)) {
            *worst = Some((id, freq));
        }
    }

    slots.into_iter().flatten().map(|(id, _)| id).product()
}

fn part1(input: &str) -> u32 {
    top_frequency_ids_product::<3, _>(input, std::convert::identity)
}

fn part2(input: &str) -> u32 {
    top_frequency_ids_product::<3, _>(input, Reverse)
}
