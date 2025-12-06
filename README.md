# Advent of Code 2025

My solutions for [Advent of Code 2025](https://adventofcode.com/2025) in Rust.

## Project Structure

```
src/
├── main.rs          # CLI entry point
├── day1/
│   ├── mod.rs       # Module declaration
│   ├── part1.rs     # Day 1, Part 1 solution
│   ├── part2.rs     # Day 1, Part 2 solution
│   └── input.txt    # Day 1 input
├── day2/
│   └── ...
```

## Usage

### Using Makefile (Recommended)

```bash
# Run a specific day and part
make run DAY=1 PART=1

# Build the project
make build

# Run tests
make test

# Clean build artifacts
make clean
```

### Using Cargo directly

```bash
# Run a specific day and part
cargo run -- --day 1 --part 1

# Build
cargo build --release

# Run tests
cargo test
```

## Adding a New Day

1. Create a new directory: `src/dayN/`
2. Create three files:
   - `mod.rs` with: `pub mod part1; pub mod part2;`
   - `part1.rs` (copy from day1/part1.rs as template)
   - `part2.rs` (copy from day1/part2.rs as template)
   - `input.txt` (paste your puzzle input)
3. Add `mod dayN;` to `src/main.rs`
4. Add the match arms in `main.rs`:
   ```rust
   (N, 1) => dayN::part1::solve(),
   (N, 2) => dayN::part2::solve(),
   ```

## Example Solution Structure

Each part should have a `solve()` function that returns `Result<String, Box<dyn std::error::Error>>`:

```rust
use std::fs;

pub fn solve() -> Result<String, Box<dyn std::error::Error>> {
    let input = fs::read_to_string("src/dayN/input.txt")?;
    let result = process_input(&input);
    Ok(result.to_string())
}

fn process_input(input: &str) -> i32 {
    // Your solution logic here
    0
}
```
