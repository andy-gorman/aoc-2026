use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;
use std::ops::DerefMut;

pub fn part1(input: &str) -> usize {
    let mut grid = Grid::new(input);
    let mut found_trace = true;
    while found_trace {
        found_trace = false;
        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                if grid[r][c] != '.' {
                    continue;
                }
                let neighbors = Neighbors::new(&grid, r, c);
                if neighbors.possible_replacement() != '.' {
                    grid[r][c] = neighbors.possible_replacement();
                    found_trace = true;
                }
            }
        }
    }
    let mut print_time = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            let base_print_time = match ch {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            print_time += base_print_time * (1 + r + c * 1000);
        }
    }
    print_time
}

pub fn part2(_input: &str) -> usize {
    0
}

struct Grid(Vec<Vec<char>>);

impl Grid {
    fn new(input: &str) -> Self {
        Grid(input.lines().map(|line| line.chars().collect()).collect())
    }
}

impl Deref for Grid {
    type Target = Vec<Vec<char>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Grid {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.0 {
            writeln!(f, "{}", row.iter().collect::<String>())?;
        }
        Ok(())
    }
}

#[derive(Eq, Hash, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Neighbors {
    left: char,
    up: char,
    right: char,
    down: char,
}

impl Neighbors {
    fn new(grid: &[Vec<char>], row: usize, col: usize) -> Self {
        Self {
            left: tile(row, col.wrapping_sub(1), grid),
            up: tile(row.wrapping_sub(1), col, grid),
            right: tile(row, col + 1, grid),
            down: tile(row + 1, col, grid),
        }
    }

    fn definite_directions(&self) -> HashSet<Direction> {
        let mut directions = HashSet::new();
        if self.left == '-' || self.left == 'L' || self.left == 'F' {
            directions.insert(Direction::Left);
        }
        if self.up == '|' || self.up == 'F' || self.up == '7' {
            directions.insert(Direction::Up);
        }
        if self.right == '-' || self.right == '7' || self.right == 'J' {
            directions.insert(Direction::Right);
        }
        if self.down == '|' || self.down == 'L' || self.down == 'J' {
            directions.insert(Direction::Down);
        }
        directions
    }

    fn unknown_neighbors(&self) -> HashSet<Direction> {
        let mut neighbors = HashSet::new();
        if self.left == '.' {
            neighbors.insert(Direction::Left);
        }
        if self.up == '.' {
            neighbors.insert(Direction::Up);
        }
        if self.right == '.' {
            neighbors.insert(Direction::Right);
        }
        if self.down == '.' {
            neighbors.insert(Direction::Down);
        }
        neighbors
    }

    fn possible_replacement(&self) -> char {
        const SHAPES: [(Direction, Direction, char); 6] = [
            (Direction::Left, Direction::Up, 'J'),
            (Direction::Left, Direction::Right, '-'),
            (Direction::Left, Direction::Down, '7'),
            (Direction::Up, Direction::Right, 'L'),
            (Direction::Up, Direction::Down, '|'),
            (Direction::Right, Direction::Down, 'F'),
        ];
        let mut dirs = self.definite_directions();
        if dirs.len() > 2 {
            return '.';
        }
        if dirs.len() == 2 {
            return SHAPES
                .iter()
                .find(|(a, b, _)| dirs.contains(a) && dirs.contains(b))
                .map(|&(_, _, ch)| ch)
                .unwrap_or('.');
        }
        dirs.extend(self.unknown_neighbors());
        if dirs.len() == 2 {
            return SHAPES
                .iter()
                .find(|(a, b, _)| dirs.contains(a) && dirs.contains(b))
                .map(|&(_, _, ch)| ch)
                .unwrap_or('.');
        }
        '.'
    }
}

fn tile(row: usize, col: usize, grid: &[Vec<char>]) -> char {
    grid.get(row)
        .and_then(|r| r.get(col))
        .copied()
        .unwrap_or('#')
}
