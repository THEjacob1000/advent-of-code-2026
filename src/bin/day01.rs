use std::cmp::Reverse;
use std::collections::HashMap;

use advent_of_code_2026::*;

const INPUT: &str = load_input!("day01");

fn part1(input: &str) -> i128 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let n = line.trim().parse::<i32>().unwrap();
        *counts.entry(n).or_insert(0usize) += 1;
    }

    let mut nums: Vec<_> = counts.into_iter().collect();
    nums.select_nth_unstable_by_key(2, |&(n, count)| (Reverse(count), n));
    nums[..3].iter().map(|&(n, _)| i128::from(n)).product()
}

fn part2(input: &str) -> i128 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let n = line.trim().parse::<i32>().unwrap();
        *counts.entry(n).or_insert(0usize) += 1;
    }

    let mut nums: Vec<_> = counts.into_iter().collect();
    nums.select_nth_unstable_by_key(2, |&(n, count)| (count, n));
    nums[..3].iter().map(|&(n, _)| i128::from(n)).product()
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}
