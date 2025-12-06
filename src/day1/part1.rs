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
            let mut numi = num.parse::<i32>().unwrap();
            numi = 
                if dir == "L" {
                    -numi
                } else {
                    numi
                };
            let res = numi + acc;
            if (res % 100) == 0 {
                password += 1;
            }
            res
        });

    password
}
