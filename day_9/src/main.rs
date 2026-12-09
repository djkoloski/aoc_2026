use std::collections::vec_deque::VecDeque;

use common::{Error, Grid, bail};

#[derive(Clone, Copy, PartialEq)]
pub enum Connection {
    Unknown,
    No,
    Yes,
}

enum Direction {
    Right = 0,
    Up = 1,
    Left = 2,
    Down = 3,
}

#[derive(Clone, PartialEq)]
pub struct Tile {
    connections: [Connection; 4],
}

impl Tile {
    fn set_edge(&mut self, d: Direction, c: Connection) {
        self.connections[d as usize] = c;
    }

    fn get_edge(&self, d: Direction) -> Connection {
        self.connections[d as usize]
    }

    fn char(&self) -> char {
        use Connection::*;

        match self.connections {
            [No, No, No, No] => '░',
            [No, Yes, No, Yes] => '│',
            [Yes, No, Yes, No] => '─',
            [Yes, Yes, No, No] => '┌',
            [No, Yes, Yes, No] => '┐',
            [Yes, No, No, Yes] => '└',
            [No, No, Yes, Yes] => '┘',
            _ => '.',
        }
    }

    fn print_time(&self) -> usize {
        match self.char() {
            '░' | '.' => 0,
            '│' => 2,
            '─' => 3,
            '┌' => 5,
            '┐' => 7,
            '└' => 11,
            '┘' => 13,
            _ => unreachable!(),
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Connection::*;

        Ok(Self {
            connections: match value {
                '#' => [No; 4],
                '.' => [Unknown; 4],
                '|' => [No, Yes, No, Yes],
                '-' => [Yes, No, Yes, No],
                'F' => [Yes, Yes, No, No],
                '7' => [No, Yes, Yes, No],
                'L' => [Yes, No, No, Yes],
                'J' => [No, No, Yes, Yes],
                _ => bail!("invalid tile"),
            },
        })
    }
}

fn apply_edges(grid: &mut Grid<Tile>) -> bool {
    let mut result = false;
    let mut finished = false;
    while !finished {
        finished = true;
        let prev = grid.clone();

        for x in 0..grid.width() {
            for y in 0..grid.height() {
                if x == 0 {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Left, Connection::No);
                } else if let Some(c @ (Connection::Yes | Connection::No)) =
                    grid.get(x - 1, y).map(|n| n.get_edge(Direction::Right))
                {
                    grid.get_mut(x, y).unwrap().set_edge(Direction::Left, c);
                }

                if x == grid.width() - 1 {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Right, Connection::No);
                } else if let Some(c @ (Connection::Yes | Connection::No)) =
                    grid.get(x + 1, y).map(|n| n.get_edge(Direction::Left))
                {
                    grid.get_mut(x, y).unwrap().set_edge(Direction::Right, c);
                }

                if y == 0 {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Down, Connection::No);
                } else if let Some(c @ (Connection::Yes | Connection::No)) =
                    grid.get(x, y - 1).map(|n| n.get_edge(Direction::Up))
                {
                    grid.get_mut(x, y).unwrap().set_edge(Direction::Down, c);
                }

                if y == grid.height() - 1 {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Up, Connection::No);
                } else if let Some(c @ (Connection::Yes | Connection::No)) =
                    grid.get(x, y + 1).map(|n| n.get_edge(Direction::Down))
                {
                    grid.get_mut(x, y).unwrap().set_edge(Direction::Up, c);
                }

                if grid
                    .get(x, y)
                    .unwrap()
                    .connections
                    .iter()
                    .filter(|c| **c == Connection::No)
                    .count()
                    == 2
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .connections
                        .iter_mut()
                        .for_each(|c| {
                            if *c == Connection::Unknown {
                                *c = Connection::Yes
                            }
                        });
                }
                if grid
                    .get(x, y)
                    .unwrap()
                    .connections
                    .iter()
                    .filter(|c| **c == Connection::Yes)
                    .count()
                    == 2
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .connections
                        .iter_mut()
                        .for_each(|c| {
                            if *c == Connection::Unknown {
                                *c = Connection::No
                            }
                        });
                }
            }
        }

        if prev != *grid {
            result = true;
            finished = false;
        }
    }

    result
}

fn calculate_cc(grid: &Grid<Tile>) -> Grid<usize> {
    let mut next = 1;
    let mut cc = Grid::default(grid.width(), grid.height());
    for y in 0..cc.height() {
        for x in 0..cc.width() {
            if !matches!(grid.get(x, y).unwrap().char(), '.' | '░') && *cc.get(x, y).unwrap() == 0
            {
                let mut frontier = VecDeque::new();
                frontier.push_back((x, y));

                while let Some((x, y)) = frontier.pop_front() {
                    if *cc.get(x, y).unwrap() == next {
                        continue;
                    }

                    let cons = grid.get(x, y).unwrap().connections;

                    cc.set(x, y, next);
                    if cons[Direction::Left as usize] == Connection::Yes && x > 0 {
                        frontier.push_back((x - 1, y));
                    }
                    if cons[Direction::Right as usize] == Connection::Yes && x < grid.width() - 1 {
                        frontier.push_back((x + 1, y));
                    }
                    if cons[Direction::Down as usize] == Connection::Yes && y > 0 {
                        frontier.push_back((x, y - 1));
                    }
                    if cons[Direction::Up as usize] == Connection::Yes && y < grid.height() - 1 {
                        frontier.push_back((x, y + 1));
                    }
                }

                next += 1;
            }
        }
    }
    cc
}

fn apply_cc(grid: &mut Grid<Tile>) {
    let cc = calculate_cc(grid);

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let c = *cc.get(x, y).unwrap();
            if c != 0 && grid.get(x, y).unwrap().char() == '.' {
                let cons = grid.get(x, y).unwrap().connections;
                if x > 0
                    && cons[Direction::Left as usize] == Connection::Unknown
                    && *cc.get(x - 1, y).unwrap() == c
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Left, Connection::No);
                }
                if x < grid.width() - 1
                    && cons[Direction::Right as usize] == Connection::Unknown
                    && *cc.get(x + 1, y).unwrap() == c
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Right, Connection::No);
                }
                if y > 0
                    && cons[Direction::Down as usize] == Connection::Unknown
                    && *cc.get(x, y - 1).unwrap() == c
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Down, Connection::No);
                }
                if y < grid.height() - 1
                    && cons[Direction::Up as usize] == Connection::Unknown
                    && *cc.get(x, y + 1).unwrap() == c
                {
                    grid.get_mut(x, y)
                        .unwrap()
                        .set_edge(Direction::Up, Connection::No);
                }
            }
        }
    }
}

#[expect(unused)]
fn display(grid: &Grid<Tile>) {
    let cc = calculate_cc(grid);

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            const COLORS: [u32; 6] = [31, 32, 33, 34, 35, 36];
            let c = *cc.get(x, y).unwrap();
            let color = if c == 0 { 90 } else { COLORS[c % COLORS.len()] };
            print!("\x1b[{color}m{}", grid.get(x, y).unwrap().char());
        }
        println!();
    }
    print!("\x1b[0m");
}

fn print_time(grid: &Grid<Tile>) -> usize {
    let mut print_time = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let base_print_time = grid.get(x, y).unwrap().print_time();
            let position_factor = 1 + y + x * 1000;
            print_time += base_print_time * position_factor;
        }
    }
    print_time
}

fn part_1(input: &Grid<Tile>) -> usize {
    let mut grid = input.clone();
    apply_edges(&mut grid);
    print_time(&grid)
}

fn part_2(input: &Grid<Tile>) -> usize {
    let mut grid = input.clone();

    while apply_edges(&mut grid) {
        apply_cc(&mut grid);
    }

    // display(&grid);

    print_time(&grid)
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::Input;

    #[test]
    fn sample_1() {
        const INPUT: &str = "\
            ...#..\n\
            ......\n\
            F...F.\n\
            L..7..\n\
            ......\n\
            ...#..\
        ";
        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 290521);
    }

    #[test]
    fn sample_2() {
        const INPUT: &str = "\
            F-7\n\
            |#|\n\
            L-J\
        ";
        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 50104);
    }

    #[test]
    fn sample_3() {
        const INPUT: &str = "\
            ..........\n\
            .|.F..|...\n\
            ..|....-..\n\
            ...L.F-..J\n\
            L...#...-.\n\
            .....-...|\n\
            ..7#L..|..\n\
            |.........\n\
            ..||..-.-.\n\
            ..........\
        ";
        let input = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&input), 1853455);
    }
}
