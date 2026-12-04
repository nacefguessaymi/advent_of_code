use std::error::Error;
use std::fs;
fn get_joltage(bank: &str, answer: &mut u64, answer2: &mut u64) -> (u64, u64) {
    let bank: Vec<char> = bank.chars().collect();
    let mut num1: u64 = 0;
    let mut num2: u64 = 0;
    let mut pos1 = 0;
    for i in 0..bank.len() {
        let cnum1: u64 = bank[i] as u64 - 0x30;
        if cnum1 > num1 && i < bank.len() - 1 {
            num1 = cnum1;
            pos1 = i
        };
    }
    for j in pos1 + 1..bank.len() {
        let cnum2: u64 = bank[j] as u64 - 0x30;
        if cnum2 > num2 {
            num2 = cnum2;
        }
    }
    let final_num = (10 * num1) + num2;
    *answer += final_num;
    let mut digits = 0;
    for n in 0..12 {}
    (*answer, *answer2)
}

pub fn main() -> Result<(), Box<dyn Error>> {
    println!("Day 3 running..");
    let banks: String = fs::read_to_string("src/day3/puzzle.txt")?;
    let mut answer: u64 = 0;
    let mut answer2: u64 = 0;
    for bank in banks.lines() {
        get_joltage(&bank, &mut answer, &mut answer2);
    }
    println!("The total output joltage is {}", answer);
    println!("The new total output joltage is {}", answer2);
    Ok(())
}
