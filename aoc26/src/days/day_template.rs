use crate::input;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);
    
    println!("Part 1: {}", 0);

    println!("Part 2: {}", 0);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let test = 10;
        println!("{}", test);
    }
}