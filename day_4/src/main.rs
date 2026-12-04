use core::str::FromStr;

use common::{Error, Lines, Result, bail};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Color {
    type Error = Error;

    fn try_from(c: char) -> Result<Self> {
        Ok(match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Unknown,
            _ => bail!("invalid color"),
        })
    }
}

struct Barcode {
    colors: Vec<Color>,
}

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Ok(Self {
            colors: s.chars().map(Color::try_from).collect::<Result<Vec<_>>>()?,
        })
    }
}

impl Barcode {
    fn cycle_length(&self) -> usize {
        'outer: for i in 1..self.colors.len() {
            let mut buf = self.colors[..i].to_vec();
            for j in 0..self.colors.len() {
                let c = self.colors[j];
                let b = buf[j % i];

                match (c, b) {
                    (Color::Unknown, _) => (),
                    (_, Color::Unknown) => buf[j % i] = c,
                    (c1, c2) if c1 == c2 => (),
                    _ => continue 'outer,
                }
            }
            return i;
        }

        self.colors.len()
    }
}

fn part_1(input: &Lines<Barcode>) -> usize {
    input.lines.iter().map(Barcode::cycle_length).sum()
}

fn part_2(input: &Lines<Barcode>) -> usize {
    let colors = input
        .lines
        .iter()
        .flat_map(|barcode| barcode.colors.iter().cloned())
        .collect::<Vec<_>>();
    Barcode { colors }.cycle_length()
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {
        const SAMPLES: [(&str, usize); 6] = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (s, c) in SAMPLES {
            assert_eq!(Barcode::from_str(s).unwrap().cycle_length(), c);
        }
    }

    #[test]
    fn part_2() {
        const BARCODE: &str =
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(Barcode::from_str(BARCODE).unwrap().cycle_length(), 16);
    }
}
