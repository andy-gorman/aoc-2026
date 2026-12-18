use aoc2026::day01::{part1, part2};

const EXAMPLE: &str =
    "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

#[test]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), 186276);
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
}
