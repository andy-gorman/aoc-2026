use itertools::Itertools;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::iter::repeat_n;

pub fn part1(input: &str) -> usize {
    let operations: Vec<&str> = input.trim_end().split(" ").collect();
    let mut results: HashMap<u32, String> = HashMap::new();

    let all =
        (1..=3).flat_map(|k| repeat_n(operations.iter().copied(), k).multi_cartesian_product());

    for input in all {
        let input_str = input.iter().join(" ");
        let result = input.iter().fold(0, |acc, x| apply_operation(x, acc));
        results.insert(result, input_str);
    }

    println!("{:#?}", results);

    results.keys().map(|&k| k as usize).sum()
}

pub fn part2(input: &str) -> usize {
    let operations: Vec<&str> = input.trim_end().split(" ").collect();
    let mut visited: HashSet<u32> = HashSet::new();
    let mut to_visit: VecDeque<u32> = VecDeque::from([0]);
    while let Some(node) = to_visit.pop_front() {
        for oper in &operations {
            let result = apply_operation(oper, node);
            if !visited.contains(&result) && result < 10_000 {
                to_visit.push_back(result);
            }
        }
        visited.insert(node);
    }
    visited.into_iter().map(|k| k as usize).sum()
}

fn apply_operation(input: &str, current: u32) -> u32 {
    match parse_token(input) {
        Some(Token::Plain(a)) => current * 10 + a,
        Some(Token::Mult(a)) => current * a,
        Some(Token::Divide(a)) => current / a,
        Some(Token::Translate(a, b)) => current
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Some(Token::Oct) => format!("{:o}", current).parse().unwrap(),
        Some(Token::Bksp) => current / 10,
        None => panic!("bad token: {input}"),
    }
}

enum Token {
    Plain(u32),
    Mult(u32),
    Divide(u32),
    Translate(u32, u32),
    Oct,
    Bksp,
}

fn parse_token(s: &str) -> Option<Token> {
    let inner = s.strip_prefix('[')?.strip_suffix(']')?;
    let num = |d: &str| d.parse::<u32>().ok();

    Some(match inner {
        "oct" => Token::Oct,
        "bksp" => Token::Bksp,
        _ => {
            if let Some((a, b)) = inner.split_once("->") {
                Token::Translate(num(a)?, num(b)?)
            } else if let Some(n) = inner.strip_prefix('*') {
                Token::Mult(num(n)?)
            } else if let Some(n) = inner.strip_prefix('/') {
                Token::Divide(num(n)?)
            } else {
                Token::Plain(num(inner)?)
            }
        }
    })
}
