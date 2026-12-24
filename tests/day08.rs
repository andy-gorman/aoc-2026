use aoc2026::day08::{part1, part2};

const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), "dceacbed");
}

#[test]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), "edebcaac");
}
