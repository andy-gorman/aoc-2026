use aoc2026::day10::{Grid, part1, part2};

const EXAMPLE_GRID: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), 48384);
}

#[test]
fn test_solve() {
    let grid = Grid::try_from(EXAMPLE_GRID).unwrap();
    let solutions = grid.solve();
    assert_eq!(solutions[0].to_string(), "DDDDRRRR");
    assert_eq!(solutions[1].to_string(), "RRRRDDDD");
    assert_eq!(solutions[2].to_string(), "DDDDRRUURRDD");
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
}
