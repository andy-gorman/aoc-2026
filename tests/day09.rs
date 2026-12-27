use aoc2026::day09::{part1, part2};

const EXAMPLE_1: &str = "\
F-7
|#|
L-J";

const EXAMPLE_2: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE_1), 50104);
    assert_eq!(part1(EXAMPLE_2), 1853455);
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE_1), 0);
}
