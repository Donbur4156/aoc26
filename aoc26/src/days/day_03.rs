use std::collections::{HashMap, HashSet};

use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);

    let mut trees:HashSet<(i32,i32)>  = HashSet::new();

    for (y, line) in input.iter().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }
    let mut square_counter = 0;
    for tree in trees.iter() {
        for t_ne in trees.iter().filter(|t| t.0 > tree.0 && tree.1 == t.1) {
            let size = t_ne.0 - tree.0;
            let t_sw = (tree.0, tree.1 + size);
            let t_se = (t_ne.0, t_ne.1 + size);
            if trees.contains(&t_sw) && trees.contains(&t_se) {
                square_counter += 1;
            }
        }
    }
    println!("Part 1: {}", square_counter);
    
    let mut square_counter = 0;
    for tree in trees.iter() {
        for t_ne in trees.iter().filter(|t| t.0 > tree.0 && t.1 >= tree.1) {
            let size_ns = t_ne.1 - tree.1;
            let size_we = t_ne.0 - tree.0;
            let t_sw = (tree.0 - size_ns, tree.1 + size_we);
            let t_se = (t_ne.0 - size_ns, t_ne.1 + size_we);
            if trees.contains(&t_sw) && trees.contains(&t_se) {
                square_counter += 1;
            }
        }
    }
    println!("Part 2: {}", square_counter);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let treegrid = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        println!("{treegrid}");
        run(treegrid);
        let treegrid = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        println!("{treegrid}");
        run(treegrid);
        let treegrid = ".#...\n....#\n.....\n#....\n...#.";
        println!("{treegrid}");
        run(treegrid);
        let treegrid = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        println!("{treegrid}");
        run(treegrid);

    }
}