utils::solution!(3);

const TREE: u8 = b'#';

fn trees(input: &[u8]) -> impl Iterator<Item = usize> + '_ {
    input
        .iter()
        .enumerate()
        .filter_map(|(idx, &c)| (c == TREE).then_some(idx))
}

fn count_squares<const ROTATED: bool>(input: &str) -> usize {
    let input = input.trim().as_bytes();
    let size = input.len().isqrt();
    let stride = size + 1;

    let mut count = 0;

    for (y, row) in input
        .chunks(stride)
        .take(size.saturating_sub(1))
        .enumerate()
    {
        let remaining_y = size - y - 1;

        for x in trees(&row[..size - 1]) {
            let a = y * stride + x;
            let remaining_x = size - x - 1;

            let max_dy = if ROTATED { x.min(remaining_y - 1) } else { 0 };

            for dy in 0..=max_dy {
                let max_dx = remaining_x.min(remaining_y - dy);

                let row_offset = dy * stride;
                let start = a + row_offset + 1;

                let c_base = a - dy;
                let d_base = c_base + row_offset;

                for offset in trees(&input[start..start + max_dx]) {
                    let dx = offset + 1;

                    let c = c_base + dx * stride;
                    let d = d_base + dx * (stride + 1);

                    if input[c] == TREE && input[d] == TREE {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn part1(input: &str) -> usize {
    count_squares::<false>(input)
}

fn part2(input: &str) -> usize {
    count_squares::<true>(input)
}
