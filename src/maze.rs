// maze.rs

use std::fs::File;
use std::io::{BufRead, BufReader};

pub type Maze = Vec<Vec<char>>;

pub fn load_maze(filename: &str) -> Maze {
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|line| line.unwrap())
        .collect();

    // Find the maximum line length to normalize all lines
    let max_length = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    lines
        .into_iter()
        .map(|line| {
            let mut chars: Vec<char> = line.chars().collect();
            // Pad shorter lines with spaces to match max_length
            while chars.len() < max_length {
                chars.push(' ');
            }
            chars
        })
        .collect()
}
