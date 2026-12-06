utils::solution!(2);

fn color_index(c: &u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("invalid color"),
    }
}

fn distance_between(current: usize, target: usize) -> usize {
    (target + 5 - current) % 6 + 1
}

fn part1(input: &str) -> usize {
    let mut distance = 0;
    let mut i = 0;

    for target in input.trim().bytes().map(|c| color_index(&c)) {
        distance += distance_between(i, target);
        i = target;
    }

    distance
}

fn part2(input: &str) -> usize {
    let mut counts = [0; 6];

    for c in input.trim().bytes() {
        counts[color_index(&c)] += 1;
    }

    let mut distance = 0;
    let mut i = 0;

    let order = b"rvbgyo";

    for target in order.iter().map(color_index) {
        let count = counts[target];

        if count == 0 {
            continue;
        }

        distance += distance_between(i, target);
        distance += (count - 1) * 6;

        i = target;
    }

    distance
}
