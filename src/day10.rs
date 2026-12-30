use std::collections::{HashMap, VecDeque};
use std::fmt;

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn opposite(&self) -> Direction {
        match *self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Direction::Up => "U",
            Direction::Down => "D",
            Direction::Left => "L",
            Direction::Right => "R",
        };
        write!(f, "{s}")
    }
}

pub struct Path(Vec<Direction>);

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self
            .0
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<String>>()
            .join("");
        write!(f, "{s}")
    }
}

impl Path {
    fn len(&self) -> usize {
        self.0.len()
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn neighbor_in_direction(&self, direction: &Direction) -> Point {
        match *direction {
            Direction::Up => Point {
                x: self.x,
                y: self.y + 1,
            },
            Direction::Down => Point {
                x: self.x,
                y: self.y.wrapping_sub(1),
            },
            Direction::Left => Point {
                x: self.x.wrapping_sub(1),
                y: self.y,
            },
            Direction::Right => Point {
                x: self.x + 1,
                y: self.y,
            },
        }
    }
}

#[derive(Eq, PartialEq, Copy, Clone)]
pub enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Cell {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Cell::Path),
            '#' => Ok(Cell::Crystal),
            '@' => Ok(Cell::Robot),
            'S' => Ok(Cell::Shelter),
            _ => Err(format!("unknown cell: {c}")),
        }
    }
}

impl Cell {
    fn to_char(self) -> char {
        match self {
            Cell::Path => '.',
            Cell::Crystal => '#',
            Cell::Robot => '@',
            Cell::Shelter => 'S',
        }
    }
}

pub struct Grid {
    grid: Vec<Vec<Cell>>,
    robots: Vec<Point>,
}

impl<'a> TryFrom<&'a str> for Grid {
    type Error = String;
    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        let mut robots = vec![];
        let mut grid = vec![];
        for (y, line) in input.lines().rev().enumerate() {
            let mut row = Vec::with_capacity(line.len());
            for (x, c) in line.chars().enumerate() {
                let cell = Cell::try_from(c)?;
                if cell == Cell::Robot {
                    robots.push(Point { x, y });
                }
                row.push(cell);
            }
            grid.push(row);
        }
        Ok(Grid { grid, robots })
    }
}

impl Grid {
    fn get(&self, p: &Point) -> Cell {
        if p.y > self.grid.len() || p.x > self.grid[p.y].len() {
            return Cell::Crystal;
        }
        self.grid[p.y][p.x]
    }

    pub fn solve(&self) -> Vec<Path> {
        self.robots
            .iter()
            .map(|r| self.robot_solve(r).unwrap())
            .collect()
    }

    fn robot_solve(&self, robot: &Point) -> Option<Path> {
        let mut q: VecDeque<Point> = VecDeque::from([*robot]);
        let mut came_from: HashMap<Point, Direction> = HashMap::new();

        while let Some(p) = q.pop_front() {
            for dir in Direction::ALL {
                let next = p.neighbor_in_direction(&dir);
                if next == *robot
                    || came_from.contains_key(&next)
                    || self.get(&next) == Cell::Crystal
                {
                    continue;
                }
                came_from.insert(next, dir);
                if self.get(&next) == Cell::Shelter {
                    let mut path = vec![];
                    let mut cur = next;
                    while let Some(&d) = came_from.get(&cur) {
                        path.push(d);
                        cur = cur.neighbor_in_direction(&d.opposite());
                    }
                    path.reverse();
                    return Some(Path(path));
                }
                q.push_back(next);
            }
        }
        None
    }
}

pub fn part1(input: &str) -> usize {
    let grids = parse_grids(input);
    let paths: Vec<Vec<Path>> = grids.iter().map(|g| g.solve()).collect();

    paths
        .iter()
        .map(|paths| paths.iter().map(|path| path.len()).sum::<usize>())
        .product()
}

pub fn part2(_input: &str) -> usize {
    0
}

pub fn parse_grids(input: &str) -> Vec<Grid> {
    input
        .trim_end()
        .split("\n\n")
        .map(|g| Grid::try_from(g).unwrap())
        .collect()
}
