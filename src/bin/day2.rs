use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;

fn main() {
    println!("Result p1: {}", p_one());
    println!("Result p2: {}", p_two());
}

fn p_one() -> isize {
    let roygbv: String = String::from("roygbv");
    let mut res: isize = 0; 
    let mut line = String::new();
    let _ = File::open("day2.txt")
        .expect("file content")
        .read_to_string(&mut line);

    let mut prev: char = 'r';
    for c in line.trim().chars() {
        let mut diff: isize = roygbv.find(c).unwrap() as isize - roygbv.find(prev).unwrap() as isize;
        if diff <= 0 {
            diff += 6;
        }
        res += diff;
        prev = c;
    }
  res
}

fn p_two() -> isize {
    // 25 because it is easier to reason about than calculate
    // 5 for each new color, blue doesnt exist so 1 less and only 4 step
    // 5 + 5 + 5 + 4 = 25
    let mut res: isize = 25;
    let mut roygbv: HashMap<char, isize> = Default::default();
    let mut line: String = String::new();
    let _ = File::open("day2.txt")
        .expect("file content")
        .read_to_string(&mut line);

    for c in line.trim().chars() {
        *roygbv.entry(c).or_insert(0) += 1; 
    }

    for c in String::from("roygbv").chars() {
        res += 6 * std::cmp::max(0, *roygbv.get(&c).unwrap_or(&0)-1);
    }
  res
}
