use std::fs;
use std::path::Path;


pub fn read_file_to_vec(input: &str) -> Vec<String> {
    input.lines().map(|s| s.to_string()).collect()
}
