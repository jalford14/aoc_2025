use std::fs;

/*
* Answer Log
* 1: 462 (too low)
* 2: 11208821 (too low)
*
*/

pub fn solve() -> Result<String, Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/day2.txt")?;

    let result = process_input(&input);

    Ok(result.to_string())
}

fn process_input(input: &str) -> i64 {
    let mut sum = 0;
    input
        .split(',')
        .for_each(|range| {
            let nums: Vec<_> = range.split('-').collect();
            let num1 = nums[0].parse::<i64>().unwrap();
            let num2 = nums[1].trim_end().parse::<i64>().unwrap();

            (num1..num2 + 1).for_each(|num| {
                let s = num.to_string();
                let len = s.len();
                if len > 0 {
                    let (l, r) = s.split_at(len / 2);
                    if l == r { 
                        sum += num 
                    }
                }
            });
        });

    sum
}
