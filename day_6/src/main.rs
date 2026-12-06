use core::{fmt, mem, str::FromStr};
use std::collections::HashMap;

use common::{Context, Error, Lines, Result};

struct Connections {
    from: usize,
    to: Vec<usize>,
}

impl FromStr for Connections {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let (from, rest) = s.split_once('-').context("connections missing dash")?;
        Ok(Self {
            from: from.parse()?,
            to: rest
                .split(',')
                .map(usize::from_str)
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}

fn orient(input: &Lines<Connections>) -> HashMap<usize, (usize, usize)> {
    let mut edges = HashMap::<_, Vec<_>>::new();
    for cons in input.lines.iter() {
        for to in cons.to.iter().cloned() {
            edges.entry(cons.from).or_default().push(to);
            edges.entry(to).or_default().push(cons.from);
        }
    }
    let side_len = edges.len().isqrt();
    let corner = *edges.iter().find(|(_, to)| to.len() == 2).unwrap().0;

    let mut coords = HashMap::new();
    let mut left = corner;
    for y in 0..side_len {
        let mut node = left;
        for x in 0..side_len {
            coords.insert(node, (x, y));
            if x < side_len - 1 {
                node = edges[&node]
                    .iter()
                    .cloned()
                    .find(|neighbor| {
                        if coords.contains_key(neighbor) {
                            return false;
                        }

                        if y == 0 {
                            edges[neighbor].len() < 4
                        } else {
                            edges[neighbor]
                                .iter()
                                .filter(|n| coords.contains_key(n))
                                .count()
                                == 2
                        }
                    })
                    .unwrap();
            }
        }
        if y < side_len - 1 {
            left = edges[&left]
                .iter()
                .cloned()
                .find(|neighbor| !coords.contains_key(neighbor))
                .unwrap();
        }
    }

    coords
}

fn part_1(input: &Lines<Connections>) -> usize {
    let coords = orient(input);
    let side_len = coords.len().isqrt();
    *coords
        .iter()
        .find(|(_, (x, y))| *x == side_len / 2 && *y == side_len / 2)
        .unwrap()
        .0
}

struct Coords {
    x: usize,
    y: usize,
}

impl fmt::Display for Coords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{},{}", self.x, self.y)
    }
}

fn part_2(input: &Lines<Connections>) -> Coords {
    let coords = orient(input);

    let l1 = coords[&1];
    let l2 = coords[&2];
    let r = coords[&2026];

    let swap = l1.0.abs_diff(l2.0) != 18;
    let inv_x = if !swap { l1.0 < l2.0 } else { l1.1 < l2.1 };
    let inv_y = if !swap { l1.1 > l2.1 } else { l1.0 > l2.0 };

    let mut d = (r.0 as isize - l1.0 as isize, r.1 as isize - l1.1 as isize);
    if swap {
        mem::swap(&mut d.0, &mut d.1);
    }
    if inv_x {
        d.0 = -d.0;
    }
    if inv_y {
        d.1 = -d.1;
    }

    Coords {
        x: (47 + d.0) as usize,
        y: (30 + d.1) as usize,
    }
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use common::Input;

    use super::*;

    #[test]
    fn sample() {
        const INPUT: &str = "\
            7-8\n\
            6-9,8\n\
            1-4,6\n\
            5-7,6,2\n\
            9-2,4\n\
            3-1\n\
            8-3\n\
        ";
        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 6);
    }
}
