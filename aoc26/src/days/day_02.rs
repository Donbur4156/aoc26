use std::{collections::HashMap, ops::Index};
use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);
    let program = input.pop().unwrap();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v',];
    
    println!("Part 1: {}", calc_distance(waypoints, program.clone()));
    
    let sort_order = "rvbgyo";
    let mut program: Vec<char> = program.chars().collect();
    program.sort_by_key(|&c| sort_order.find(c).unwrap_or(usize::MAX));
    
    println!("Part 2: {}", calc_distance(waypoints, program.into_iter().collect()));
}

pub fn calc_distance(waypoints: [char; 6], program: String) -> usize {
    let mut position_ind = 0;
    let mut counter = 0;
    for instruction in program.chars() {
        if let Some(p) = waypoints.iter().position(|x| x == &instruction) {
            counter += (p + 5 - position_ind) % 6 + 1;
            position_ind = p;
        }
    }
    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let waypoints = ['r', 'o', 'y', 'g', 'b', 'v',];
        println!("{}", calc_distance(waypoints, "roygbv".to_string()));
        println!("{}", calc_distance(waypoints, "vbgyor".to_string()));
        println!("{}", calc_distance(waypoints, "vvvvvv".to_string()));
    }
}