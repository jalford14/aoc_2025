use clap::Parser;
use std::process;

mod day1;
// Add more days as you create them:
// mod day2;
// mod day3;
// etc.

#[derive(Parser, Debug)]
#[command(name = "aoc_2025")]
#[command(about = "Advent of Code 2025 Solutions", long_about = None)]
struct Args {
    /// Day number (1-25)
    #[arg(short, long)]
    day: u8,

    /// Part number (1 or 2)
    #[arg(short, long)]
    part: u8,
}

fn main() {
    let args = Args::parse();

    if args.day < 1 || args.day > 25 {
        eprintln!("Error: Day must be between 1 and 25");
        process::exit(1);
    }

    if args.part < 1 || args.part > 2 {
        eprintln!("Error: Part must be 1 or 2");
        process::exit(1);
    }

    let result = match (args.day, args.part) {
        (1, 1) => day1::part1::solve(),
        (1, 2) => day1::part2::solve(),
        // Add more days as you implement them:
        // (2, 1) => day2::part1::solve(),
        // (2, 2) => day2::part2::solve(),
        _ => {
            eprintln!("Error: Day {} part {} not yet implemented", args.day, args.part);
            process::exit(1);
        }
    };

    match result {
        Ok(answer) => println!("Answer: {}", answer),
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}
