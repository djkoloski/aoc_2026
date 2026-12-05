use core::str::FromStr;
use std::{
    collections::{HashSet, vec_deque::VecDeque},
    io::prelude::BufRead,
};

use common::{Context, Error, Input, Result, bail};

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace { src: usize, dst: usize },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, mut value: usize) -> usize {
        match self {
            Self::Append(n) => value * 10 + n,
            Self::Multiply(n) => value * n,
            Self::Divide(n) => value / n,
            Self::Replace { src, dst } => {
                if *src == 0 && value == 0 {
                    return *dst;
                }
                let mut base = 1;
                let mut result = 0;
                while value > 0 {
                    let mut digit = value % 10;
                    if digit == *src {
                        digit = *dst;
                    }
                    value /= 10;
                    result += digit * base;
                    base *= 10;
                }
                result
            }
            Self::Octal => {
                let mut base = 1;
                let mut result = 0;
                while value > 0 {
                    let digit = value % 8;
                    value /= 8;
                    result += digit * base;
                    base *= 10;
                }
                result
            }
            Self::Backspace => value / 10,
        }
    }
}

fn c2u(c: char) -> usize {
    c as usize - '0' as usize
}

fn parse_int(chars: &mut impl Iterator<Item = char>) -> Result<usize> {
    Ok(match chars.next().context("button ended before int")? {
        n @ '0'..='9' => c2u(n),
        _ => bail!("invalid character for int"),
    })
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let mut chars = s.chars();

        if chars.next().context("button ended before [")? != '[' {
            bail!("expected [");
        }

        Ok(match chars.next().context("button ended before command")? {
            a @ '0'..='9' => match chars.next().context("button ended before closing brace")? {
                '-' => match chars.next().context("button ended before arrow head")? {
                    '>' => Button::Replace {
                        src: c2u(a),
                        dst: parse_int(&mut chars)?,
                    },
                    _ => bail!("invalid character after -"),
                },
                ']' => Button::Append(c2u(a)),
                _ => bail!("invalid character after a"),
            },
            '*' => Button::Multiply(parse_int(&mut chars)?),
            '/' => Button::Divide(parse_int(&mut chars)?),
            'o' => Button::Octal,
            'b' => Button::Backspace,
            _ => bail!("invalid button"),
        })
    }
}

struct Buttons {
    buttons: Vec<Button>,
}

impl Input for Buttons {
    fn parse_reader<R: BufRead>(mut reader: R) -> Result<Self> {
        let mut buf = String::new();
        reader.read_to_string(&mut buf)?;
        Ok(Self {
            buttons: buf
                .trim()
                .split(' ')
                .map(Button::from_str)
                .collect::<Result<Vec<_>>>()?,
        })
    }
}

fn visit(input: &Buttons, max_dist: usize) -> usize {
    let mut visited = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back((0, 0));

    while let Some((value, dist)) = frontier.pop_front() {
        if !visited.insert(value) {
            continue;
        }

        if dist == max_dist {
            continue;
        }

        for button in input.buttons.iter() {
            let next = button.apply(value);
            if next <= 9999 {
                frontier.push_back((next, dist + 1));
            }
        }
    }

    visited.iter().sum()
}

fn part_1(input: &Buttons) -> usize {
    visit(input, 3)
}

fn part_2(input: &Buttons) -> usize {
    visit(input, 10000)
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_1() {
        let input = Input::parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(part_1(&input), 4268);
    }

    #[test]
    fn sample_2() {
        let input = Input::parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        assert_eq!(part_2(&input), 35332647);
    }
}
