use std::collections::HashMap;

pub fn part1(input: &str) -> i32 {
    let nums: Vec<i32> = to_ints(input);
    let mut entries: Vec<_> = ints_to_counted_entries(nums);
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.truncate(3);

    entries.iter().map(|&(k, _)| k).product()
}

pub fn part2(input: &str) -> i32 {
    let nums: Vec<i32> = to_ints(input);
    let mut entries: Vec<_> = ints_to_counted_entries(nums);
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    entries.truncate(3);

    entries.iter().map(|&(k, _)| k).product()
}

fn to_ints(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().expect("invalid number"))
        .collect()
}

fn ints_to_counted_entries(input: Vec<i32>) -> Vec<(i32, usize)> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &n in &input {
        *counts.entry(n).or_insert(0) += 1;
    }

    counts.iter().map(|(&k, &v)| (k, v)).collect()
}
