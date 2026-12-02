use aoc2026::day02::part1;

#[test]
fn part1_roygbv() {
    assert_eq!(part1("roygbv"), 11);
}

#[test]
fn part1_vbgyor() {
    assert_eq!(part1("vbgyor"), 30);
}

#[test]
fn part1_vvvvvv() {
    assert_eq!(part1("vvvvvv"), 35);
}
