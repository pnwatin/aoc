use std::collections::HashSet;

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

impl Pattern {
    fn from_str(value: &str) -> Option<Self> {
        let ret = match value {
            "oct" => Pattern::Octal,
            "bksp" => Pattern::Backspace,
            x if x.starts_with('*') => Pattern::Multiply(x.strip_prefix('*')?.parse().ok()?),
            x if x.starts_with('/') => Pattern::Divide(x.strip_prefix('/')?.parse().ok()?),
            x if x.contains("->") => {
                let (a, b) = x.split_once("->")?;
                Pattern::Replace(a.parse().ok()?, b.parse().ok()?)
            }
            x => Pattern::Append(x.parse().ok()?),
        };

        Some(ret)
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
        .filter_map(|s| Pattern::from_str(s.strip_prefix('[').unwrap().strip_suffix(']').unwrap()))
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
