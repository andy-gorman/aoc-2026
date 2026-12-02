use std::collections::HashMap;
const COLOR_ARRAY: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part1(path: &str) -> usize{
    let mut current: char = 'r';
    let mut total_dist: usize = 0;

    for c in path.chars() {
        let next_idx = color_index(c);
        let cur_idx = color_index(current);
        if cur_idx < next_idx {
            total_dist += next_idx - cur_idx
        } else { 
            total_dist += 6 - (cur_idx - next_idx);
        }
        current = c;
    }
    total_dist
}

pub fn part2(path: &str) -> usize {
    // Build a map of counts of letters
    let mut counts: HashMap<char, usize>  = HashMap::new();

    for c in path.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut distance: usize = 0;
    let mut cur: char = 'r';
    let mut next: char = cur;
    let mut cur_idx: usize = color_index(cur);
    let mut next_idx: usize = cur_idx;

    // iterate n = length of path times: 
    //   starting at idx = color_idx: 
    //   Find the longest path by subtracting one from idx (looping back around from 0).
    for _ in 0..path.len() {
        let mut count = counts.get(&cur).copied().unwrap_or(0);
        // Find the longest distance where we still have characters available
        while count == 0 {
            next_idx = (next_idx + COLOR_ARRAY.len() - 1) % COLOR_ARRAY.len();
            next = COLOR_ARRAY[next_idx]; 

            count = counts.get(&next).copied().unwrap_or(0);
        }

        if cur_idx < next_idx {
            distance += next_idx - cur_idx
        } else { 
            distance += 6 - (cur_idx - next_idx);
        }
        
        *counts.entry(next).or_insert(0) -=1;
        cur = next;
        cur_idx = next_idx;

    }
    distance

}

const fn color_index(c: char) -> usize {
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
