use std::collections::HashSet;
use itertools::{Combinations, Itertools};
use std::iter::repeat_n;

use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);

    let colors = ['r', 'o', 'y', 'g', 'b', 'v',];

    let mut instructions_total = 0;
    for barcode in input.clone() {
        let mut instr_len = 1;
        'instr: loop {
            for instr_comb in repeat_n(colors, instr_len).multi_cartesian_product() {
                if impr_prove_instruction(&instr_comb, &barcode) {
                    instructions_total += instr_len;
                    break 'instr
                }
            }
            instr_len += 1;
        }
    }
    println!("Part 1: {}", instructions_total);
    
    let mut negativ: HashSet<Vec<char>> = HashSet::new();
    let barcode = input.concat();
    let mut instr_len = 1;
    'instr: loop {
        let teiler: Vec<usize> = (1..=instr_len / 2).filter(|&t| instr_len % t == 0).collect();
        for instr_comb in repeat_n(colors, instr_len).multi_cartesian_product() {
            let ist_vielfaches = teiler.iter().any(|&t| {
                let muster = &instr_comb[..t];
                instr_comb.chunks(t).all(|chunk| chunk == muster) && negativ.contains(muster)
            });
            if ist_vielfaches {
                continue;
            }
            if impr_prove_instruction(&instr_comb, &barcode) {
                break 'instr
            }
            negativ.insert(instr_comb);
        }
        println!("{instr_len}");
        instr_len += 1;
    }
    
    println!("Part 2: {}", instr_len);
}

fn prove_instruction(instruction: Vec<char>, barcode: String) -> bool {
    let mut instructions = instruction.iter().copied().cycle();
    for c in barcode.chars() {
        if c != instructions.next().unwrap() && c != '?' {
            return false
        }
    }
    return true
}

fn impr_prove_instruction(instruction: &[char], barcode: &str) -> bool {
    barcode
        .chars()
        .zip(instruction.iter().copied().cycle())
        .all(|(b,inst)| b == '?' || b == inst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let test = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        run(test);
    }
}