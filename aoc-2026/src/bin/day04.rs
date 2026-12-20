utils::solution!(4);

fn is_seq_valid(barcode: &[u8], seq: usize) -> bool {
    (0..seq).all(|i| {
        let mut chars = barcode.iter().skip(i).step_by(seq).filter(|&&b| b != b'?');

        let known_char = chars.next();

        chars.all(|c| Some(c) == known_char)
    })
}

fn instructions_needed(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&seq| is_seq_valid(barcode, seq))
        .unwrap_or(barcode.len())
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|l| l.as_bytes())
        .map(instructions_needed)
        .sum()
}

fn part2(input: &str) -> usize {
    let barcode = input.replace("\n", "");
    let barcode = barcode.as_bytes();

    instructions_needed(barcode)
}
