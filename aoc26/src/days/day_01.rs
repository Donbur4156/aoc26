use std::collections::HashMap;
use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);
    let mut id_counter: HashMap<String, i32> = HashMap::new();

    for number in input {
        if let Some(count) = id_counter.get_mut(&number) {
            *count += 1;
        }
        else {
            id_counter.insert(number, 1);
        }
    }
    
    let mut id_counts: Vec<_> = id_counter.iter().collect();
    
    id_counts.sort_by(|a,b| b.1.cmp(a.1));
    println!("Part 1: The multiplication of the 3 max IDs is: {}", get_last_n_objects_multiplied(id_counts.clone(), 3));
    
    id_counts.sort_by(|a,b| a.1.cmp(b.1));
    println!("Part 2: The multiplication of the 3 min IDs is: {}", get_last_n_objects_multiplied(id_counts.clone(), 3));
}

fn get_last_n_objects_multiplied(id_list: Vec<(&String, &i32)>, n: usize) -> i32 {
    let mut solution = 1;
    for id_max in id_list.into_iter().take(n) {
        let idnumber: i32 = id_max.0.trim().parse().unwrap();
        solution *= idnumber;
    }
    solution
}