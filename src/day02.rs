pub fn part1(path: &str) -> u64 {
    let mut current: char = 'r';
    let mut total_dist: u64 = 0;

    for c in path.chars() {
        let next_idx = color_index(c);
        let cur_idx = color_index(current);
        if cur_idx < next_idx {
            total_dist += u64::from(next_idx) - u64::from(cur_idx)
        } else { 
            total_dist += 6 - (u64::from(cur_idx) - u64::from(next_idx));
        }
        current = c;
    }
    total_dist
}

pub fn part2(path: &str) -> u64 {
    let mut current: char = 'r';
    let mut total_dist: u64 = 0;

    for c in path.chars() {
        let next_idx = color_index(c);
        let cur_idx = color_index(current);
        if cur_idx < next_idx {
            total_dist += u64::from(next_idx) - u64::from(cur_idx)
        } else { 
            total_dist += 6 - (u64::from(cur_idx) - u64::from(next_idx));
        }
        current = c;
    }
    total_dist
}

const fn color_index(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid character in input string"),
    }
}
