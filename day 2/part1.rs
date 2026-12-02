
use std::fs;

fn calc_dist(instructions: &str) -> usize {
    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos = 0;
    for i in instructions.chars() {
        pos += 1;
        while rainbow[pos % rainbow.len()] != i {
            pos += 1;
        }
    }
    pos
}

fn main() {
    let instructions = fs::read_to_string("input.txt").expect("Could not read file");
    let instructions = instructions.trim();
    let result = calc_dist(instructions);
    println!("{}", result);
}
