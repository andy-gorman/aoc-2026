use aoc2026::day05::{part1, part2};

#[test]
fn part1_example() {
    assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
}

#[test]
fn part2_example() {
    assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
}
