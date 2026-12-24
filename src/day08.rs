pub fn part1(input: &str) -> String {
    let input_vars = parse_input(input);
    find_substr(
        input_vars.seed,
        input_vars.password_start,
        input_vars.password_len,
    )
}

pub fn part2(input: &str) -> String {
    let mut input_vars = parse_input(input);
    input_vars.password_start += 100000000000000;

    find_substr(
        input_vars.seed,
        input_vars.password_start,
        input_vars.password_len,
    )
}

fn find_substr(seed: &str, start: usize, len: usize) -> String {
    let chars: Vec<char> = seed.chars().collect();
    (start..start + len).map(|i| find_char(&chars, i)).collect()
}

fn find_char(seed: &[char], loc: usize) -> char {
    if loc < seed.len() {
        return seed[loc];
    }
    let iter_num: usize = iter_num(seed.len(), loc);
    let seek = (iter_length(seed.len(), iter_num) - loc) + (iter_num - 1);
    find_char(seed, seek - 1)
}

fn iter_length(seed_len: usize, iter_num: usize) -> usize {
    seed_len + (iter_num * (1 + iter_num) / 2)
}

fn iter_num(seed_len: usize, loc: usize) -> usize {
    ((1 + 8 * (loc - seed_len)).isqrt() - 1) / 2 + 1
}

struct Input<'a> {
    seed: &'a str,
    password_start: usize,
    password_len: usize,
}

fn field<'a>(lines: &mut impl Iterator<Item = &'a str>, name: &str) -> &'a str {
    lines
        .next()
        .unwrap_or_else(|| panic!("Missing line for {name}"))
        .split_once(":")
        .unwrap_or_else(|| panic!("Malformed {name}"))
        .1
        .trim()
}

fn parse_input(input: &str) -> Input<'_> {
    let mut lines = input.lines();
    let seed = field(&mut lines, "seed");
    let password_start: usize = field(&mut lines, "password_start")
        .parse()
        .expect("Invalid password start");
    let password_len: usize = field(&mut lines, "password_len")
        .parse()
        .expect("Invalid password length");

    Input {
        seed,
        password_start: password_start - 1,
        password_len,
    }
}

fn fill(seed: &[char], mut start: usize, mut len: usize, out: &mut Vec<char>) {
    while len > 0 {
        if start < seed.len() {
            let n = len.min(seed.len() - start);
            out.extend_from_slice(&seed[start..start + n]);
            start += n;
            len -= n;
        } else {
            let k = iter_num(seed.len(), start);
            let end = iter_length(seed.len(), k);
            let n = len.min(end - start); // piece stays inside iteration k
            let lo = end - (start + n - 1) + k - 2; // source of the piece's last char
            let mark = out.len();
            fill(seed, lo, n, out); // source range, forward order
            out[mark..].reverse(); // reverse in place, no temp
            start += n;
            len -= n;
        }
    }
}
