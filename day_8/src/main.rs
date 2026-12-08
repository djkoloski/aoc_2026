use std::io::BufRead;

use common::{Context, Input, Result, bail};

struct Settings {
    seed: String,
    start: usize,
    length: usize,
}

impl Input for Settings {
    fn parse_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut lines = reader.lines();

        let line = lines.next().context("missing seed line")??;
        let (prefix, seed) = line.split_once(": ").context("invalid seed line")?;
        if prefix != "Seed" {
            bail!("input must start with seed line");
        }

        let line = lines.next().context("missing password start line")??;
        let (prefix, start) = line
            .split_once(": ")
            .context("invalid password start line")?;
        if prefix != "Password start" {
            bail!("input must start with password start line");
        }

        let line = lines.next().context("missing password length line")??;
        let (prefix, length) = line
            .split_once(": ")
            .context("invalid password length line")?;
        if prefix != "Password length" {
            bail!("input must start with seed line");
        }

        Ok(Self {
            seed: seed.to_string(),
            start: start.parse()?,
            length: length.parse()?,
        })
    }
}

fn iter_offset(seed: &str, index: usize) -> (usize, usize) {
    assert!(index > seed.len());
    let n = index - seed.len();

    // sum(1..=x) = x * (x + 1) / 2
    // x * (x + 1) / 2 = n
    // (1/2)x^2 + (1/2)x - n = 0
    // a = 1/2
    // b = 1/2
    // c = -n
    // x = (-b +- sqrt(b^2 - 4ac)) / 2a
    // x = -1/2 +- sqrt(1/4 + 2n)
    // starting from 1: 1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5
    let x = ((2.0 * n as f64 + 0.25).sqrt() - 0.5).ceil() as usize;
    let b = x * (x - 1) / 2;
    let o = n - b;

    (x, o)
}

fn get_char(seed: &str, index: usize) -> char {
    if index <= seed.len() {
        return seed.chars().nth(index - 1).unwrap();
    }

    let (iter, offset) = iter_offset(seed, index);
    get_char(seed, iter + iter - offset)
}

fn get_string(seed: &str, start: usize, length: usize) -> String {
    let mut result = String::new();
    for i in 0..length {
        result.push(get_char(seed, start + i));
    }
    result
}

fn part_1(input: &Settings) -> String {
    get_string(&input.seed, input.start, input.length)
}

fn part_2(input: &Settings) -> String {
    get_string(&input.seed, input.start + 100000000000000, input.length)
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iter_offset() {
        assert_eq!(iter_offset("abcde", 6), (1, 1));
        assert_eq!(iter_offset("abcde", 7), (2, 1));
        assert_eq!(iter_offset("abcde", 60), (10, 10));
    }

    #[test]
    fn test_get_char() {
        assert_eq!(get_char("abcde", 1), 'a');
        assert_eq!(get_char("abcde", 2), 'b');
        assert_eq!(get_char("abcde", 6), 'a');
        assert_eq!(get_char("abcde", 7), 'c');
        assert_eq!(get_char("abcde", 8), 'b');
        assert_eq!(get_char("abcde", 9), 'e');
        assert_eq!(get_char("abcde", 10), 'd');
        assert_eq!(get_char("abcde", 11), 'c');
        assert_eq!(get_char("abcde", 60), 'd');
        assert_eq!(get_char("abcde", 61), 'c');
        assert_eq!(get_char("abcde", 62), 'e');
        assert_eq!(get_char("abcde", 63), 'a');
        assert_eq!(get_char("abcde", 64), 'c');
    }

    #[test]
    fn test_get_string() {
        assert_eq!(get_string("abcde", 60, 8), "dceacbed");
    }
}
