use aoc2026::day07::{part1, part2};

const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), "10185,13797");
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), "0,0");
}
