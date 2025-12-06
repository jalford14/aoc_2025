use std::fs;

pub fn solve() -> Result<String, Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/day1.txt")?;
    
    let result = process_input(&input);
    
    Ok(result.to_string())
}

fn process_input(input: &str) -> i32 {
    let mut password = 0;
    input
        .split("\n")
        .fold(50, |acc, code| {
            if code == "" { return acc }

            let (dir, num) = code.split_at(1);
            let numi = num.parse::<i32>().unwrap();
            let res = 
                if dir == "L" {
                    -numi + acc
                } else {
                    numi + acc
                };

            if res > 99 {
                password += (res / 100).abs();
                res % 100
            } else if res < 0{
                if acc != 0 {
                    password += 1;
                }
                password += (res / 100).abs();
                (res % 100) + 100 
            } else if res == 0 {
                password += 1;
                0
            } else {
                res
            }
        });

    password
}
