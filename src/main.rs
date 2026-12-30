use std::{env, fs, process};

use aoc2026::*;

/// Usage: cargo run --release -- <day>   (e.g. `cargo run --release -- 1`)
/// Reads the puzzle input from `inputs/dayNN.txt`.
fn main() {
    let day: u32 = env::args()
        .nth(1)
        .and_then(|d| d.parse().ok())
        .unwrap_or_else(|| {
            eprintln!("usage: aoc2026 <day>");
            process::exit(1);
        });

    let path = format!("inputs/day{day:02}.txt");
    let input = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("failed to read {path}: {e}");
        process::exit(1);
    });

    macro_rules! run {
        ($day:ident) => {
            (
                $day::part1(&input).to_string(),
                $day::part2(&input).to_string(),
            )
        };
    }

    let (p1, p2) = match day {
        1 => run!(day01),
        2 => run!(day02),
        3 => run!(day03),
        4 => run!(day04),
        5 => run!(day05),
        6 => run!(day06),
        7 => run!(day07),
        8 => run!(day08),
        9 => run!(day09),
        10 => run!(day10),
        _ => {
            eprintln!("day {day} is not implemented");
            process::exit(1);
        }
    };

    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
}
