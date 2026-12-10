use std::collections::HashMap;

pub fn part1(input: &str) -> usize {
    let barcodes = to_barcodes(input);
    let mut sum = 0;
    for barcode in barcodes {
        
        sum += find_instruction(barcode).unwrap_or_else(|| panic!("no instruction found for barcode: {barcode}"));
    }
    sum
}


pub fn part2(input: &str) -> usize {
    let barcode = input.replace(['\n', '\r'], "");
    find_instruction(&barcode).unwrap_or_else(|| panic!("no instruction found for barcode: {barcode}"))
}

fn find_instruction(barcode: &str) -> Option<usize> {

    let mut positions: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in  barcode.chars().enumerate().filter(|&(_, c)| c != '?') { 
        positions.entry(c).or_default().push(i);
    }

    if positions.len() == 0 {
        return Some(1);
    }
    
    for n in positions.len()..=barcode.len() {
        if fits(&positions, n)  {
            return Some(n);

        }
    }

    None
}

fn fits(positions: &HashMap<char, Vec<usize>>, n: usize) -> bool {
        let mut maybe = vec!['?'; n];
        for (&c, is) in positions {
            for i in is {
                let maybe_loc = i % n;
                if maybe[maybe_loc] != c && maybe[maybe_loc] != '?' {
                    return false;
                } else if maybe[maybe_loc] == '?' {
                    maybe[maybe_loc] = c;
                }
            }
        }
        true
}

fn to_barcodes(input: &str) -> Vec<&str> {
    input
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .collect()
}

