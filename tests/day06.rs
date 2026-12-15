use aoc2026::day06::{part1, part2};

const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), 6);
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
}
