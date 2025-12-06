use std::fs;

pub fn solve() -> Result<String, Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/day2.txt")?;

    let result = process_input(&input);

    Ok(result.to_string())
}

fn process_input(input: &str) -> i32 {
    0
}
