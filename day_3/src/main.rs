use common::{Error, Grid, Result, bail};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Empty,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self> {
        Ok(match value {
            '.' => Self::Empty,
            '#' => Self::Tree,
            _ => bail!("invalid tile"),
        })
    }
}

fn part_1(grid: &Grid<Tile>) -> usize {
    let mut result = 0;

    for x in 0..grid.width() {
        for y in 0..grid.height() {
            if *grid.get(x, y).unwrap() == Tile::Empty {
                continue;
            }

            let max_size = usize::min(grid.width() - x - 1, grid.height() - y - 1);
            for i in 1..=max_size {
                if *grid.get(x + i, y).unwrap() == Tile::Tree
                    && *grid.get(x, y + i).unwrap() == Tile::Tree
                    && *grid.get(x + i, y + i).unwrap() == Tile::Tree
                {
                    result += 1;
                }
            }
        }
    }

    result
}

fn part_2(grid: &Grid<Tile>) -> usize {
    let mut result = 0;

    for x in 0..grid.width() - 1 {
        for y in 0..grid.height() - 1 {
            if *grid.get(x, y).unwrap() == Tile::Empty {
                continue;
            }

            let right_space = grid.width() - x - 1;
            let left_space = x;
            let top_space = grid.height() - y - 1;

            // We can find the maximum size of the square by adding the right
            // and left space, and taking the minimum with the top space. This
            // is conceptually starting with an un-rotated square filling the
            // right space, then rotating it and increasing the size by one
            // until the left space is filled as well. The top space acts as a
            // bound on the total size of the square because each increase in
            // size moves the top of the square up.
            let max_size = usize::min(left_space + right_space, top_space);
            for s in 1..=max_size {
                // If the size of the square is greater than the available right
                // space, then we have to have at least some minimum rotation.
                // That rotation is equal to the difference between the right
                // space and square size (with a minimum of 0).
                let min_rot = s.saturating_sub(right_space);
                // The square can't be rotated more than the available left
                // space, and the rotation must also be less than the size.
                let max_rot = usize::min(s - 1, left_space);
                for r in min_rot..=max_rot {
                    // The lower left corner of the square is (x,y). The vector
                    // towards the lower right corner is (s-r,r), and the vector
                    // towards the top left corner is (-r,s-r). The vector
                    // towards the top right corner is the sum of the two:
                    // (s-2r,s).
                    if *grid.get(x + s - r, y + r).unwrap() == Tile::Tree
                        && *grid.get(x - r, y + s - r).unwrap() == Tile::Tree
                        && *grid.get(x + s - 2 * r, y + s).unwrap() == Tile::Tree
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    result
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use common::Input;

    use super::*;

    #[test]
    fn part_1_samples() {
        const INPUTS: &[(&str, usize)] = &[
            (
                "\
                    #...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#\n\
                ",
                1,
            ),
            (
                "\
                    .#..#\n\
                    .....\n\
                    .....\n\
                    .#..#\n\
                    .....\n\
                ",
                1,
            ),
            (
                "\
                    .....\n\
                    .....\n\
                    .##..\n\
                    .##..\n\
                    .....\n\
                ",
                1,
            ),
            (
                "\
                    #.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#\n\
                ",
                1,
            ),
            (
                "\
                    #..#\n\
                    .##.\n\
                    .##.\n\
                    #..#\n\
                ",
                2,
            ),
            (
                "\
                    #...#\n\
                    .....\n\
                    ..#.#\n\
                    .....\n\
                    #.#.#\n\
                ",
                2,
            ),
            (
                "\
                    #...#..\n\
                    .......\n\
                    ..#...#\n\
                    .......\n\
                    #...#..\n\
                    .......\n\
                    ..#...#\n\
                ",
                2,
            ),
            (
                "\
                    .##..\n\
                    .##.#\n\
                    .....\n\
                    #.##.\n\
                    ..##.\n\
                ",
                2,
            ),
            (
                "\
                    #.#.#\n\
                    .....\n\
                    #.#.#\n\
                    .....\n\
                    #.#.#\n\
                ",
                5,
            ),
            (
                "\
                    #####\n\
                    #####\n\
                    #####\n\
                    #####\n\
                    #####\n\
                ",
                30,
            ),
        ];

        for (input, output) in INPUTS {
            let input = Input::parse(input).unwrap();
            assert_eq!(part_1(&input), *output);
        }
    }

    #[test]
    fn part_2_samples() {
        const INPUTS: &[(&str, usize)] = &[
            (
                "\
                    #...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#\n\
                ",
                1,
            ),
            (
                "\
                    .#...\n\
                    ....#\n\
                    .....\n\
                    #....\n\
                    ...#.\n\
                ",
                1,
            ),
            (
                "\
                    ..#..\n\
                    .....\n\
                    #...#\n\
                    .....\n\
                    ..#..\n\
                ",
                1,
            ),
            (
                "\
                    ....#..\n\
                    .......\n\
                    #......\n\
                    .......\n\
                    ......#\n\
                    .......\n\
                    ..#....\n\
                ",
                1,
            ),
            (
                "\
                    #..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#\n\
                ",
                6,
            ),
            (
                "\
                    ..#....\n\
                    ....#..\n\
                    .#....#\n\
                    ...#...\n\
                    #....#.\n\
                    ..#....\n\
                    ....#..\n\
                ",
                6,
            ),
            (
                "\
                    #.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#\n\
                ",
                5,
            ),
            (
                "\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                ",
                196,
            ),
        ];

        for (i, (input, output)) in INPUTS.into_iter().enumerate() {
            let input = Input::parse(input).unwrap();
            assert_eq!(part_2(&input), *output, "test case {i} failed");
        }
    }
}
