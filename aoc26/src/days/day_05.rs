use core::num;
use std::{collections::{HashSet, VecDeque}, iter::repeat};

use itertools::Itertools;

use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);
    let zeile = input.pop().unwrap();
    let instructions = map_instructions(zeile);
    
    let combinations: Vec<Vec<String>> = (1..=3)
        .flat_map(|k| repeat(instructions.iter().cloned()).take(k).multi_cartesian_product())
        .collect();
    let mut reaching_numbers: HashSet<i32> = HashSet::new();
    for combination in combinations {
        let mut value = 0;
        for instruction in combination {
            value = match_instruction(value, instruction);
        }
        reaching_numbers.insert(value);
    }
    let reaching_numbers_sum: i32 = reaching_numbers.iter().sum();
    println!("Part 1: {}", reaching_numbers_sum);
    
    let mut instruction_order = VecDeque::new();
    instruction_order.push_back(0);
    let mut reaching_numbers: HashSet<i32> = HashSet::new();
    while let Some(value) = instruction_order.pop_front() {
        for instr in instructions.clone() {
            let value_tmp = match_instruction(value, instr);
            if value_tmp < 10000 && reaching_numbers.insert(value_tmp) {
                instruction_order.push_back(value_tmp);
            }
        }
    }
    let reaching_numbers_sum: i32 = reaching_numbers.iter().sum();
    println!("Part 2: {}", reaching_numbers_sum);
}

fn match_instruction(value: i32, instruction: String) -> i32 {
    match instruction.as_str() {
        "oct" => octal(value),
        "bksp" => backspace(value),
        s if s.starts_with("*") => multiply(value, s),
        s if s.starts_with("/") => divide(value, s),
        s if s.contains("->") => replace_(value, s),
        _ => append(value, instruction.parse().unwrap())
    }
}

fn map_instructions(mut input: String) -> Vec<String> {
    input
        .split_whitespace()
        .map(|s| {
            let mut chars = s.chars();
            chars.next();
            chars.next_back();
            chars.as_str().to_string()
        })
        .collect()
}

fn append(value: i32, number: i32) -> i32 {
    value * 10 + number
}

fn multiply(value: i32, number: &str) -> i32 {
    let mut number = number.chars();
    number.next();
    let mut number: i32 = number.as_str().parse().unwrap();
    value * number
}

fn divide(value: i32, number: &str) -> i32 {
    let mut number = number.chars();
    number.next();
    let mut number: i32 = number.as_str().parse().unwrap();
    value / number
}

fn replace_(value: i32, argument: &str) -> i32 {
    let mut argument = argument.chars();
    let a = argument.next();
    let b = argument.next_back();
    let mut value = value.to_string();
    let mut value = value.replace(a.unwrap(), &b.unwrap().to_string());
    value.parse().unwrap()
}

fn octal(value: i32) -> i32 {
    format!("{:o}", value).parse().unwrap()
}

fn backspace(value: i32) -> i32 {
    value / 10
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let test = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();
        let instructions = map_instructions(test);
        println!("append: 4 -> 3: {}", append(4, 3));
        println!("append: 0 -> 3: {}", append(0, 3));
        println!("multiply: 3 * 4: {}", multiply(3, "*4"));
        println!("divide: 16/4: {}", divide(16, "/4"));
        println!("divide: 16/3: {}", divide(16, "/3"));
        println!("divide: 17/3: {}", divide(17, "/3"));
        println!("replace: 4252; 2 -> 4: {}", replace_(4252, "2->4"));
        println!("octal: 123: {}", octal(123));
        println!("backspace: 2345 {}", backspace(2345));
    }
}