use std::collections::HashMap;
use std::fs;
use std::cmp::Reverse;

fn main() {
    day_1_1()
}

fn day_1_1() {
    let nums: Vec<i32> = fs::read_to_string("inputs/1")
        .unwrap()
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect();

    let mut tracker: HashMap<i32, usize> = HashMap::new();

    for &num in &nums {
        *tracker.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = tracker.into_iter().collect();

    pairs.sort_by_key(|&(_, count)| Reverse(count));

    let result: i32 = pairs.iter().take(3)
        .map(|&(num, _)| num)
        .product();

    println!("Day 1 A 1: {result}")

    pairs.sort_by_key(|&(_, count)| count);

    let result: i32 = pairs.iter().take(3)
        .map(|&(num, _)| num)
        .product();

    println!("Day 1 A 2: {result}")
}
