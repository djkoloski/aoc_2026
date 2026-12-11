use core::{mem, str::FromStr};

use common::{Context, Error, Lines, bail};

#[derive(Debug)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn eval(&self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc + x,
            Self::Sub(x) => x - acc,
        }
    }

    fn reverse(&self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc - x,
            Self::Sub(x) => x - acc,
        }
    }
}

#[derive(Debug)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn split(&self) -> (i64, i64) {
        match self {
            Self::Lt(x) => (*x - 1, *x),
            Self::Gt(x) => (*x, *x + 1),
        }
    }

    fn eval(&self, acc: i64) -> bool {
        match self {
            Self::Lt(x) => acc < *x,
            Self::Gt(x) => acc > *x,
        }
    }
}

impl FromStr for Instruction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut pieces = s.split(' ');
        if pieces.next().context("unexepected end of input")? != "acc" {
            bail!("expected acc");
        }
        if pieces.next().context("unexepected end of input")? != "=" {
            bail!("expected =");
        }

        let lhs = pieces.next().context("unexepected end of input")?;
        let op = if lhs == "acc" {
            if pieces.next().context("unexepected end of input")? != "+" {
                bail!("expected +");
            }
            Op::Add(pieces.next().context("unexepected end of input")?.parse()?)
        } else {
            if pieces.next().context("unexepected end of input")? != "-" {
                bail!("expected -");
            }
            if pieces.next().context("unexepected end of input")? != "acc" {
                bail!("expected acc after -");
            }
            Op::Sub(lhs.parse()?)
        };

        let cond = if pieces.next() == Some("if") {
            if pieces.next().context("unexepected end of input")? != "acc" {
                bail!("expected acc");
            }
            let sign = pieces.next().context("unexepected end of input")?;
            let value = pieces.next().context("unexepected end of input")?.parse()?;
            Some(match sign {
                "<" => Cond::Lt(value),
                ">" => Cond::Gt(value),
                _ => bail!("invalid conditional"),
            })
        } else {
            None
        };

        Ok(Self { op, cond })
    }
}

impl Instruction {
    fn execute(&self, acc: &mut i64) {
        if self.cond.as_ref().is_some_and(|cond| !cond.eval(*acc)) {
            return;
        }

        *acc = self.op.eval(*acc);
    }
}

fn part_1(input: &Lines<Instruction>) -> i64 {
    let mut acc = 2026;
    for i in input.lines.iter() {
        i.execute(&mut acc);
    }
    acc
}

fn compact_accs(mut accs: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    accs.sort();

    let mut result = Vec::new();
    let (mut lower, mut upper) = accs[0];
    for (l, u) in accs.into_iter().skip(1) {
        if upper + 1 >= l {
            upper = i64::max(u, upper);
        } else {
            result.push((lower, upper));
            lower = l;
            upper = u;
        }
    }
    result.push((lower, upper));
    result
}

fn part_2(input: &Lines<Instruction>) -> usize {
    let mut accs = vec![(2026, 2026)];
    for instruction in input.lines.iter().rev() {
        if let Some(cond) = instruction.cond.as_ref() {
            let (sl, su) = cond.split();
            let mut new_accs = Vec::new();
            for acc in accs {
                if !cond.eval(acc.0) {
                    if sl < acc.0 {
                        new_accs.push((acc.0, acc.1));
                    } else {
                        new_accs.push((acc.0, i64::min(sl, acc.1)));
                    }
                }
                if !cond.eval(acc.1) {
                    if su > acc.1 {
                        new_accs.push((acc.0, acc.1));
                    } else {
                        new_accs.push((i64::max(su, acc.0), acc.1));
                    }
                }

                let mut rl = instruction.op.reverse(acc.0);
                let mut ru = instruction.op.reverse(acc.1);
                if rl > ru {
                    mem::swap(&mut rl, &mut ru);
                }
                if cond.eval(rl) {
                    if sl < rl {
                        new_accs.push((rl, ru));
                    } else {
                        new_accs.push((rl, i64::min(sl, ru)));
                    }
                }
                if cond.eval(ru) {
                    if su > ru {
                        new_accs.push((rl, ru));
                    } else {
                        new_accs.push((i64::max(su, rl), ru));
                    }
                }
            }
            accs = compact_accs(new_accs);
        } else {
            for acc in accs.iter_mut() {
                let rl = instruction.op.reverse(acc.0);
                let ru = instruction.op.reverse(acc.1);
                *acc = (i64::min(rl, ru), i64::max(rl, ru));
            }
        }
    }
    accs.iter().map(|(l, u)| u - l + 1).sum::<i64>() as usize
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use common::Input;

    use super::*;

    #[test]
    fn sample_input() {
        const INPUT: &str = "\
            acc = acc + 48 if acc < 460\n\
            acc = 1538 - acc\n\
            acc = 2109 - acc if acc > 1055\n\
            acc = acc + 513\n\
            acc = acc + -8 if acc > 1554\n\
            acc = 3937 - acc\n\
            acc = 4773 - acc if acc > 2385\n\
            acc = acc + 1 if acc > 2380\n\
            acc = 4765 - acc if acc < 2382\n\
            acc = acc + -1 if acc < 2384\n\
            acc = 4769 - acc if acc < 2385\n\
            acc = acc + -359\
        ";
        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 3545);
        assert_eq!(part_2(&input), 40);
    }
}
