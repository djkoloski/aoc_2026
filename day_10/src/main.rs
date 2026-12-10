use std::{
    cmp::Ordering,
    collections::{HashSet, binary_heap::BinaryHeap, vec_deque::VecDeque},
    io::BufRead,
};

use common::{Error, Grid, Input, Result, bail};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Wall,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self> {
        Ok(match value {
            '.' => Self::Path,
            '#' => Self::Wall,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => bail!("invalid char"),
        })
    }
}

pub struct Region {
    tiles: Grid<Tile>,
}

pub struct Regions {
    regions: Vec<Region>,
}

impl Input for Regions {
    fn parse_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut regions = Vec::new();

        let mut width = 0;
        let mut height = 0;
        let mut elements = Vec::new();
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                regions.push(Region {
                    tiles: Grid::from_elements(width, height, elements),
                });
                width = 0;
                height = 0;
                elements = Vec::new();
                continue;
            }

            width = 0;
            for c in line.trim_end().chars() {
                elements.push(Tile::try_from(c)?);
                width += 1;
            }
            height += 1;
        }

        regions.push(Region {
            tiles: Grid::from_elements(width, height, elements),
        });

        Ok(Self { regions })
    }
}

fn calculate_distances(region: &Region) -> Grid<usize> {
    let mut dist = Grid::from_elements(
        region.tiles.width(),
        region.tiles.height(),
        vec![usize::MAX; region.tiles.width() * region.tiles.height()],
    );
    let mut frontier = VecDeque::new();
    for (x, y) in region.tiles.iter() {
        if *region.tiles.get(x, y).unwrap() == Tile::Shelter {
            frontier.push_back((0, (x, y)));
        }
    }

    while let Some((d, (x, y))) = frontier.pop_front() {
        if *dist.get(x, y).unwrap() <= d {
            continue;
        }
        dist.set(x, y, d);

        if x > 0 && *region.tiles.get(x - 1, y).unwrap() != Tile::Wall {
            frontier.push_back((d + 1, (x - 1, y)));
        }
        if x < region.tiles.width() - 1 && *region.tiles.get(x + 1, y).unwrap() != Tile::Wall {
            frontier.push_back((d + 1, (x + 1, y)));
        }
        if y > 0 && *region.tiles.get(x, y - 1).unwrap() != Tile::Wall {
            frontier.push_back((d + 1, (x, y - 1)));
        }
        if y < region.tiles.height() - 1 && *region.tiles.get(x, y + 1).unwrap() != Tile::Wall {
            frontier.push_back((d + 1, (x, y + 1)));
        }
    }

    dist
}

fn part_1(input: &Regions) -> usize {
    input
        .regions
        .iter()
        .map(|region| {
            let dist = calculate_distances(region);

            region
                .tiles
                .iter()
                .filter_map(|(x, y)| {
                    (*region.tiles.get(x, y).unwrap() == Tile::Robot)
                        .then_some(*dist.get(x, y).unwrap())
                })
                .sum::<usize>()
        })
        .product()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Right,
    Up,
    Left,
    Down,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Right, Self::Up, Self::Left, Self::Down];

    fn apply(&self, mut coords: (usize, usize)) -> (usize, usize) {
        match self {
            Self::Right => coords.0 += 1,
            Self::Up => coords.1 += 1,
            Self::Left => coords.0 -= 1,
            Self::Down => coords.1 -= 1,
        }

        coords
    }
}

fn calculate_heuristic(robots: &[(usize, usize)], dist: &Grid<usize>) -> usize {
    *robots
        .iter()
        .map(|(x, y)| dist.get(*x, *y).unwrap())
        .max()
        .unwrap()
}

fn solve_broadcast(region: &Region) -> usize {
    let dist = calculate_distances(region);

    struct Node {
        robots: Vec<(usize, usize)>,
        heuristic: usize,
        distance: usize,
    }

    impl PartialEq for Node {
        fn eq(&self, other: &Self) -> bool {
            self.heuristic + self.distance == other.heuristic + other.distance
        }
    }

    impl Eq for Node {}

    impl PartialOrd for Node {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for Node {
        fn cmp(&self, other: &Self) -> Ordering {
            let lhs = self.heuristic + self.distance;
            let rhs = other.heuristic + other.distance;
            lhs.cmp(&rhs).reverse()
        }
    }

    let mut visited = HashSet::new();
    let mut frontier = BinaryHeap::new();
    let robots = region
        .tiles
        .iter()
        .filter(|(x, y)| *region.tiles.get(*x, *y).unwrap() == Tile::Robot)
        .collect::<Vec<_>>();
    let heuristic = calculate_heuristic(&robots, &dist);
    frontier.push(Node {
        robots,
        heuristic,
        distance: 0,
    });

    while let Some(node) = frontier.pop() {
        if visited.contains(&node.robots) {
            continue;
        }
        visited.insert(node.robots.clone());

        if node
            .robots
            .iter()
            .all(|(x, y)| *region.tiles.get(*x, *y).unwrap() == Tile::Shelter)
        {
            return node.distance;
        }

        for d in Direction::ALL {
            let mut robots = node.robots.iter().map(|p| d.apply(*p)).collect::<Vec<_>>();
            for (i, r) in robots.iter_mut().enumerate() {
                if *region.tiles.get(r.0, r.1).unwrap() == Tile::Wall {
                    *r = node.robots[i];
                }
            }
            let heuristic = calculate_heuristic(&robots, &dist);

            frontier.push(Node {
                robots,
                heuristic,
                distance: node.distance + 1,
            });
        }
    }

    panic!("no solution");
}

fn part_2(input: &Regions) -> usize {
    input.regions.iter().map(solve_broadcast).product()
}

fn main() {
    common::solve(part_1, part_2).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::Input;

    #[test]
    fn sample() {
        const INPUT: &str = "\
            ###################\n\
            #@#...#@....#@....#\n\
            #.#.#.#.###.#.#####\n\
            #...#.#.#.#.#.#...#\n\
            #.#####.#.#.#.#.#.#\n\
            #....S#...#S#...#S#\n\
            ###################\n\
            \n\
            #########################\n\
            #@..#.#@....#@..#.#@....#\n\
            #.###.#.#####.#.#.#####.#\n\
            #.....#.#...#.#.#.#.#...#\n\
            #####.#.#.###.###.#.#.###\n\
            #....S#....S#....S#....S#\n\
            #########################\n\
            \n\
            #########################\n\
            #@..#...#@....#.#@......#\n\
            #.#.#.#.#.#####.#.#.#####\n\
            #.#...#.#.#.....#.#.....#\n\
            #.#######.#.###.#.#####.#\n\
            #...#...#.#...#.#.#...#.#\n\
            #.#.#.###.###.#.#.###.#.#\n\
            #.#....S#.....#S#...#..S#\n\
            #########################\n\
        ";

        let regions = Input::parse(INPUT).unwrap();
        assert_eq!(part_1(&regions), 48384);
    }
}
