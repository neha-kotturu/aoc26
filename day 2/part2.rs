use std::fs;

fn calc_dist(instructions: &[char]) -> usize {
    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos = 0;
    for i in instructions {
        pos += 1;
        while rainbow[pos % rainbow.len()] != *i {
            pos += 1;
        }
    }
    pos
}

fn main() {
    let instructions = fs::read_to_string("input.txt").expect("Could not read file");
    let instructions = instructions.trim();
    let rank = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut sorted_instructions: Vec<char> = instructions.chars().collect();
    sorted_instructions.sort_by_key(|c| rank.iter().position(|&x| x == *c).unwrap());    
    let result = calc_dist(&sorted_instructions);
    println!("{}", result);
}