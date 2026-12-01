use std::collections::HashMap;
use std::io::{BufReader, BufRead};

fn main() {
    println!("Problem 1: {}", p_one());
    println!("Problem 2: {}", p_two());
}

fn create_hashmap() -> HashMap<u32, u32> {
    let mut count: HashMap<u32, u32> = HashMap::new();
    let file = std::fs::File::open("day1.txt").unwrap();
    
    for line in BufReader::new(file).lines() {
        let line: u32 = line
            .unwrap()
            .trim()
            .parse()
            .expect("should be num");
        let cur = count.entry(line).or_insert(0);
        *cur += 1;
    };
    count
}

fn p_one() -> u32 {
    let mut res: u32 = 1;
    let mut count: HashMap<u32, u32> = create_hashmap();
    
    for _ in 0..3 {
        let mut key: u32 = 0;
        let mut value: u32 = 0;
        for (k, val) in &count {
            if *count.get(&k).unwrap() > value {
                value = *val;
                key = *k;
            }
        }
        res *= count.remove_entry(&key).unwrap().0;
    };
    res
}

fn p_two() -> u32 {
    let mut res: u32 = 1;
    let mut count: HashMap<u32, u32> = create_hashmap();

    for _ in 0..3 {
        let mut key: u32 = 1000;
        let mut value: u32 = 1000;
        for (k, val) in &count {
            if *count.get(&k).unwrap() < value {
                value = *val;
                key = *k;
            }
        }
        res *= count.remove_entry(&key).unwrap().0;
    };
    res
}
