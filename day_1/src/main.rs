use std::collections::HashMap;

use common::{Lines, solve};

fn count_ids(input: &Lines<usize>) -> Vec<usize> {
    let mut counts = HashMap::<_, usize>::new();

    for id in input.lines.iter().cloned() {
        *counts.entry(id).or_default() += 1;
    }

    let mut frequencies = counts.into_iter().collect::<Vec<_>>();
    frequencies.sort_by_key(|(_, freq)| *freq);

    frequencies.into_iter().map(|(id, _)| id).collect()
}

fn part_1(input: &Lines<usize>) -> usize {
    let frequencies = count_ids(input);
    frequencies[frequencies.len() - 3..]
        .iter()
        .cloned()
        .product()
}

fn part_2(input: &Lines<usize>) -> usize {
    let frequencies = count_ids(input);
    frequencies[..3].iter().cloned().product()
}

fn main() {
    solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use common::Input;

    use super::*;

    #[test]
    fn sample() {
        const INPUT: &str = "\
            57\n\
            57\n\
            55\n\
            57\n\
            76\n\
            78\n\
            57\n\
            45\n\
            43\n\
            78\n\
            43\n\
            76\n\
            43\n\
            78\n\
            57\n\
            45\n\
            57\n\
            76\n\
            43\n\
            43\n\
            76\n\
        ";

        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 186276);
        assert_eq!(part_2(&input), 193050);
    }
}
