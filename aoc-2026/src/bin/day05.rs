use std::{collections::HashSet, sync::LazyLock};

use regex::{Captures, Regex};

utils::solution!(5);

#[derive(Debug)]
enum Pattern {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

type Constructor = fn(&Captures<'_>) -> Option<Pattern>;

static PATTERNS: LazyLock<[(Regex, Constructor); 6]> = LazyLock::new(|| {
    [
        (Regex::new(r"^\[(\d+)\]$").unwrap(), |c| {
            Some(Pattern::Append(c[1].parse().ok()?))
        }),
        (Regex::new(r"^\[\*(\d+)\]$").unwrap(), |c| {
            Some(Pattern::Multiply(c[1].parse().ok()?))
        }),
        (Regex::new(r"^\[/(\d+)\]$").unwrap(), |c| {
            Some(Pattern::Divide(c[1].parse().ok()?))
        }),
        (Regex::new(r"^\[(\d+)->(\d+)\]$").unwrap(), |c| {
            Some(Pattern::Replace(c[1].parse().ok()?, c[2].parse().ok()?))
        }),
        (Regex::new(r"^\[oct\]$").unwrap(), |_| Some(Pattern::Octal)),
        (Regex::new(r"^\[bksp\]$").unwrap(), |_| {
            Some(Pattern::Backspace)
        }),
    ]
});

impl Pattern {
    fn parse(input: &str) -> Option<Self> {
        PATTERNS
            .iter()
            .find_map(|(regex, constructor)| constructor(&regex.captures(input)?))
    }

    fn apply(&self, mut target: usize) -> usize {
        match *self {
            Pattern::Append(x) if target == 0 => x,
            Pattern::Append(x) => target * 10 + x,
            Pattern::Multiply(x) => target * x,
            Pattern::Divide(x) => target / x,
            Pattern::Replace(a, b) => {
                assert!(a <= 9 && b <= 9);

                let mut result = 0;
                let mut place = 1;

                loop {
                    let digit = target % 10;
                    let digit = if digit == a { b } else { digit };

                    result += digit * place;

                    target /= 10;

                    if target == 0 {
                        break;
                    }

                    place *= 10;
                }

                result
            }
            Pattern::Octal => {
                let mut result = 0;
                let mut place = 1;

                while target > 0 {
                    result += (target % 8) * place;

                    target /= 8;
                    place *= 10;
                }

                result
            }
            Pattern::Backspace => target / 10,
        }
    }
}

fn patterns(input: &str) -> Vec<Pattern> {
    input
        .split_whitespace()
        .filter_map(Pattern::parse)
        .collect()
}

fn part1(input: &str) -> usize {
    let patterns = patterns(input);

    let mut reached = HashSet::from([0_usize]);
    let mut frontier = vec![0];
    let mut next_frontier = vec![];

    let mut remaining = 3;

    while remaining > 0 && !frontier.is_empty() {
        for &i in frontier.iter() {
            for p in patterns.iter() {
                let x = p.apply(i);

                let is_new = reached.insert(x);

                if is_new && remaining != 1 {
                    next_frontier.push(x);
                }
            }
        }

        std::mem::swap(&mut frontier, &mut next_frontier);
        next_frontier.clear();
        remaining -= 1;
    }

    reached.iter().sum()
}

fn part2(input: &str) -> usize {
    let patterns = patterns(input);

    let mut reached = [false; 10_000];
    let mut stack = vec![0_usize];

    reached[0] = true;

    while let Some(n) = stack.pop() {
        for p in patterns.iter() {
            let x = p.apply(n);

            let valid = reached.get(x);

            if valid.is_none_or(|&x| x) {
                continue;
            }

            reached[x] = true;
            stack.push(x);
        }
    }

    reached
        .iter()
        .enumerate()
        .filter_map(|(i, reached)| reached.then_some(i))
        .sum()
}
