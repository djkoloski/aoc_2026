use common::{Chars, Error, Result, bail};

#[derive(Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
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
            _ => bail!("invalid color"),
        })
    }
}

fn part_1(input: &Chars<Color>) -> usize {
    let mut pos = 0;
    for c in input.elements.iter().cloned() {
        let current_color = pos % 6;
        let next_color = c as usize;

        pos += 6 - current_color + next_color;
        if current_color < next_color {
            pos -= 6;
        }
    }

    pos
}

fn part_2(input: &Chars<Color>) -> usize {
    let mut counts = [0; 6];
    for color in input.elements.iter().cloned() {
        counts[color as usize] += 1;
    }

    let mut color = 0;
    let mut total = 6 * counts[0];
    for i in (1..6).rev() {
        if counts[i] > 0 {
            total += (6 + i - color) % 6;
            color = i;
            total += 6 * (counts[i] - 1);
        }
    }

    total
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use common::Input;

    use super::*;

    #[test]
    fn part_1_sample_1() {
        assert_eq!(part_1(&Input::parse("obbvb").unwrap()), 16);
    }

    #[test]
    fn part_1_sample_2() {
        assert_eq!(part_1(&Input::parse("roygbv").unwrap()), 11);
    }

    #[test]
    fn part_1_sample_3() {
        assert_eq!(part_1(&Input::parse("vbgyor").unwrap()), 30);
    }

    #[test]
    fn part_1_sample_4() {
        assert_eq!(part_1(&Input::parse("vvvvvv").unwrap()), 35);
    }

    #[test]
    fn part_2_sample_1() {
        assert_eq!(part_2(&Input::parse("rybryb").unwrap()), 32);
    }

    #[test]
    fn part_2_sample_2() {
        assert_eq!(part_2(&Input::parse("vrvbvg").unwrap()), 33);
    }

    #[test]
    fn part_2_sample_3() {
        assert_eq!(part_2(&Input::parse("groovyyoyo").unwrap()), 55);
    }

    #[test]
    fn part_2_sample_4() {
        assert_eq!(part_2(&Input::parse("roybgvroygbvroygbv").unwrap()), 103);
    }
}
