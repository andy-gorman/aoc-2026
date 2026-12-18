pub fn part1(input: &str) -> usize {
    let grid = to_grid(input);
    let mut count = 0;

    for (y, line) in grid.iter().enumerate() {
        for (x, &cell) in line.iter().enumerate() {
            if cell == Cell::Tree {
                for seek in (y + 1)..grid.len() {
                    if grid[seek][x] == Cell::Tree {
                        let dist = seek - y;
                        if x + dist < line.len()
                            && grid[y][x + dist] == Cell::Tree
                            && grid[seek][x + dist] == Cell::Tree
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

pub fn part2(input: &str) -> usize {
    let grid = to_grid(input);
    let trees = to_trees(&grid);
    let mut count = 0;
    for (i, p1) in trees.iter().enumerate() {
        for p2 in &trees[i + 1..] {
            let dx = p2.x - p1.x;
            let dy = p2.y - p1.y;

            let c3 = cell_at(&grid, p2.x - dy, p2.y + dx);
            let c4 = cell_at(&grid, p1.x - dy, p1.y + dx);
            if c3 == Cell::Tree && c4 == Cell::Tree {
                count += 1;
            }
        }
    }
    count / 2
}

fn cell_at(grid: &[Vec<Cell>], x: i32, y: i32) -> Cell {
    let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
        return Cell::Ground; // negative coordinate
    };
    grid.get(y)
        .and_then(|row| row.get(x))
        .copied()
        .unwrap_or(Cell::Ground)
}

fn to_grid(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| Cell::try_from(c).expect("Invalid grid"))
                .collect()
        })
        .collect()
}

fn to_trees(grid: &[Vec<Cell>]) -> Vec<Point> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &c)| c == Cell::Tree)
                .map(move |(x, _)| Point {
                    x: x as i32,
                    y: y as i32,
                })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Cell {
    Ground, // .
    Tree,   // '#'
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Cell::Ground),
            '#' => Ok(Cell::Tree),
            other => Err(format!("unexpected cell: {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point {
    x: i32,
    y: i32,
}
