use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "02"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("inputs/", DAY, ".txt");

const TEST: &str = "obbvb"; // TODO: Add the test input
const WAYPOINTS: &str = "roygbv";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle

        let mut current_idx = 0;
        let mut answer = 0;

        let line = reader.lines().next().unwrap()?;

        for color in line.chars() {
            let next_idx = WAYPOINTS.find(color).unwrap();

            answer += (next_idx + 5 - current_idx) % 6 + 1;
            current_idx = next_idx;
        }

        Ok(answer)
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(16, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut instructions_left = [0usize; 6];

        let line = reader.lines().next().unwrap()?;

        for color in line.chars() {
            let idx = WAYPOINTS.find(color).unwrap();
            instructions_left[idx] += 1;
        }

        let mut current_idx = 0;
        let mut answer = 0;

        while let Some(next_idx) = (0..6)
            .map(|steps_back| (current_idx + 6 - steps_back) % 6)
            .find(|&idx| instructions_left[idx] > 0)
        {
            instructions_left[next_idx] -= 1;
            answer += (next_idx + 5 - current_idx) % 6 + 1;
            current_idx = next_idx;
        }

        Ok(answer)
    }

    assert_eq!(32, part2(BufReader::new("rybryb".as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
