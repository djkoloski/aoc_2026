use core::{
    fmt,
    ops::{Add, Div, Mul, Neg, Sub},
    str::FromStr,
};
use std::collections::HashMap;

use common::{Context as _, Error, Lines, Result};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    const ZERO: Self = Self { x: 0.0, y: 0.0 };
    const ONE: Self = Self { x: 1.0, y: 1.0 };
}

impl Neg for Vec2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Div for Vec2 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Mul for Vec2 {
    type Output = Self;

    fn mul(self, rhs: Vec2) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:>4},{:>4})", self.x, self.y)
    }
}

#[derive(Clone)]
enum Relation {
    At(Vec2),
    From(Vec2, String),
    Between(String, String),
}

impl FromStr for Relation {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        if let Some(coord) = s.strip_prefix("at ") {
            let (x, y) = coord
                .split_once(',')
                .context("expected comma-separated coords")?;
            Ok(Self::At(Vec2 {
                x: x.parse()?,
                y: y.parse()?,
            }))
        } else if let Some(pair) = s.strip_prefix("between ") {
            let (a, b) = pair
                .split_once(" and ")
                .context("expected pair of locations")?;
            Ok(Self::Between(a.to_string(), b.to_string()))
        } else {
            let (coord, location) = s
                .split_once(" from ")
                .context("expected offset from location")?;
            let (x, y) = coord
                .split_once(',')
                .context("expected comma-separated coords")?;
            Ok(Self::From(
                Vec2 {
                    x: x.parse()?,
                    y: y.parse()?,
                },
                location.to_string(),
            ))
        }
    }
}

struct Description {
    location: String,
    relation: Relation,
}

impl FromStr for Description {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let (location, relation) = s
            .split_once(" is ")
            .context("expected location description")?;
        Ok(Self {
            location: location.to_string(),
            relation: relation.parse()?,
        })
    }
}

struct Matrix {
    rows: usize,
    cols: usize,
    elements: Vec<Vec2>,
}

impl Matrix {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            elements: vec![Vec2::ZERO; rows * cols],
        }
    }

    fn set(&mut self, row: usize, col: usize, value: Vec2) {
        self.elements[col + row * self.cols] = value;
    }

    fn get(&self, row: usize, col: usize) -> Vec2 {
        self.elements[col + row * self.cols]
    }

    fn swap_row(&mut self, a: usize, b: usize) {
        for i in 0..self.cols {
            self.elements.swap(i + a * self.cols, i + b * self.cols);
        }
    }

    fn mul_add(&mut self, src: usize, k: Vec2, dst: usize) {
        for i in 0..self.cols {
            let value = self.get(src, i) * k + self.get(dst, i);
            self.set(dst, i, value);
        }
    }

    fn gaussian_eliminate(&mut self) {
        let mut last_row = 0;
        for c in 0..self.cols - 1 {
            // Find row with nonzero leader
            let nz = (last_row..self.rows).find(|row| self.get(*row, c) != Vec2::ZERO);
            if let Some(nz) = nz {
                // Swap up
                self.swap_row(last_row, nz);

                // Reduce
                for i in last_row + 1..self.rows {
                    let k = -(self.get(i, c) / self.get(last_row, c));
                    self.mul_add(last_row, k, i);
                }

                last_row += 1;
            }
        }
        // Reduce up
        for r in (0..last_row).rev() {
            let c = (0..self.cols)
                .find(|col| self.get(r, *col) != Vec2::ZERO)
                .unwrap();

            let k = self.get(r, c);
            self.mul_add(r, (-k + Vec2::ONE) / k, r);

            for s in 0..r {
                let k = self.get(s, c);
                self.mul_add(r, -k, s);
            }
        }
    }
}

fn solve_position(descriptions: &[Description], name: &str) -> Vec2 {
    let mut name_to_index = HashMap::new();
    for description in descriptions.iter() {
        let index = name_to_index.len();
        name_to_index
            .entry(description.location.as_str())
            .or_insert(index);
        match &description.relation {
            Relation::At(_) => (),
            Relation::From(_, base) => {
                let index = name_to_index.len();
                name_to_index.entry(base.as_str()).or_insert(index);
            }
            Relation::Between(a, b) => {
                let index = name_to_index.len();
                name_to_index.entry(a.as_str()).or_insert(index);

                let index = name_to_index.len();
                name_to_index.entry(b.as_str()).or_insert(index);
            }
        }
    }

    let aug = name_to_index.len();
    let mut mat = Matrix::new(descriptions.len(), aug + 1);
    for (row, description) in descriptions.iter().enumerate() {
        let l = name_to_index[description.location.as_str()];
        match &description.relation {
            Relation::At(vec2) => {
                mat.set(row, l, Vec2::ONE);
                mat.set(row, aug, *vec2);
            }
            Relation::From(vec2, base) => {
                mat.set(row, l, Vec2::ONE);
                mat.set(row, name_to_index[base.as_str()], -Vec2::ONE);
                mat.set(row, aug, *vec2);
            }
            Relation::Between(a, b) => {
                mat.set(row, l, Vec2::ONE * 2.0);
                mat.set(row, name_to_index[a.as_str()], -Vec2::ONE);
                mat.set(row, name_to_index[b.as_str()], -Vec2::ONE);
            }
        }
    }

    mat.gaussian_eliminate();

    let i = name_to_index[name];
    for r in 0..mat.rows {
        if mat.get(r, i) == Vec2::ONE {
            return mat.get(r, aug);
        }
    }

    panic!("failed to solve for location of {name}");
}

fn part_1(input: &Lines<Description>) -> Vec2 {
    solve_position(&input.lines, "SHOVEL")
}

fn part_2(input: &Lines<Description>) -> Vec2 {
    solve_position(&input.lines, "X")
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    use common::Input;

    #[test]
    fn sample_input() {
        const INPUT: &str = "\
            A is at 10606,13707\n\
            B is +17,-161 from A\n\
            C is -91,+60 from D\n\
            E is at 10379,13888\n\
            G is +0,-0 from H\n\
            SHOVEL is between F and C\n\
            F is at 9960,13817\n\
            D is between E and B\n\
        ";

        let input = Input::parse(INPUT).unwrap();
        assert_eq!(
            part_1(&input),
            Vec2 {
                x: 10185.0,
                y: 13797.0
            }
        );
    }
}
