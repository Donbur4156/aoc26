use std::{collections::HashSet, time::Instant};
use itertools::{Combinations, Itertools, all};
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
    
    let barcode = input.concat();
    let barcode_blocks: Vec<char> = barcode.chars().collect();
    let mut instr_len = 1;
    'instr: loop {
        if prove_blockwise(barcode_blocks.clone(), instr_len) {
            break;
        }
        instr_len += 1;
    }
    
    println!("Part 2: {}", instr_len);
}

fn impr_prove_instruction(instruction: &[char], barcode: &str) -> bool {
    barcode
        .chars()
        .zip(instruction.iter().copied().cycle())
        .all(|(b,inst)| b == '?' || b == inst)
}

fn prove_blockwise(blocks: Vec<char>, chunk_size: usize) -> bool {
    fn check_block(block: &[char], muster: &[char]) -> bool {
        for (b, m) in block.iter().zip(muster) {
            if !(b == &'?' || m == &'?' || b == m) {
                return false;
            }
        }
        true
    } 
    for block in blocks.chunks(chunk_size) {
        if !blocks.chunks(chunk_size).all(|b| check_block(b, block)) {
            return false
        }
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let test = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        run(test);
    }
    
    #[test]
    fn test_blockwise() {
        let test = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let mut input = crate::input::read_file_to_vec(test);
        let barcode = input.concat();
        let mut counter = 1;
        let blocks: Vec<char> = barcode.chars().collect();
        loop {
            println!("{counter}");
            if prove_blockwise(blocks.clone(), counter) {
                break;
            }
            counter += 1;
        }
        println!("{counter}")
    }
}