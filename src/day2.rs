// use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

pub fn do_it() {
    let cycle = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let chars: Vec<char> = fs::read_to_string("inputs/2_test")
        .unwrap()
        .lines()
        .nth(0)
        .unwrap()
        .chars()
        .into_iter()
        .map(|c| c)
        .collect();

    let mut cursor: usize = 0;
    let mut counter: usize = 0;
    let mut total: usize = 0;

    for cc in &chars {
        let stotal = total;
        while total == stotal {
            cursor += 1;
            counter += 1;
            if cc == cycle.get(cursor % cycle.len()).unwrap() {
                total += counter;
                counter = 0;
            }
        }
    }

    println!("Day 2 A 1: {total}");

    let mut tracker: HashMap<char, usize> = HashMap::new();
    
    for &cc in &chars {
        *tracker.entry(cc).or_insert(0) += 1;
    }

    // let pairs: Vec<(char, usize)> = tracker.into_iter().collect();
    // println!("{:?}", pairs);


    total = 0;
    
    let offset: usize = cycle.iter()
        .position(|c| c == chars.get(0).unwrap())
        .unwrap();


    for (i, char) in cycle.iter().enumerate() {
        println!("{}: {}", char, cycle.len() - (i + offset));
        match tracker.get(char) {
            Some(v) => total += v * (cycle.len() - (i + offset)),
            None => {}
        }
    }

    // for (i, pair) in pairs.iter().enumerate() {
    //     total += pairs[(i + offset) % cycle.len()].1 * (cycle.len() - i);
    // }


    println!("Day 2 A 2: {total}");
    //
    //     pairs.sort_by_key(|&(_, count)| Reverse(count));
    //
    //     let result: i32 = pairs.iter().take(3).map(|&(num, _)| num).product();
    //
    //
    //     pairs.sort_by_key(|&(_, count)| count);
    //
    //     let result: i32 = pairs.iter().take(3).map(|&(num, _)| num).product();
    //
    //     println!("Day 2 A 2: {result}");
}
