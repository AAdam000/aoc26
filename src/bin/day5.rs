use std::collections::HashSet;
use std::fs;
fn main() {
    println!("Result p1: {}", p_one());
    println!("Reuslt p2: {}", p_two());
}

fn update_num(mut res: i32, combination: String) -> i32 {
    res = res.max(0);
    for tok in combination.split(' ') {
        let num_s: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
        let num: i32 = num_s.parse().unwrap_or(0);
        if tok.contains("->") {
            let from = tok.chars().nth(1).unwrap();
            let to = tok.chars().nth(4).unwrap();
            let s = res.to_string().replace(from, &to.to_string());
            res = s.parse().unwrap();
        }
        else if tok.contains("bksp") {
            res /= 10;
        }
        else if tok.contains("*") {
            res *= num;
        }
        else if tok.contains("/") {
            res /= num; 
        }
        else if tok.contains("oct") {
            res = format!("{:o}", res).parse().unwrap();
        }
        else {
            res = res * 10 + num; 
        }
    }
    res
}
    
fn p_one() -> i32 {
    let mut res: i32 = 0;
    let mut res_sum: HashSet<i32> = HashSet::new();
    let lines = fs::read_to_string("day5.txt")
        .expect("File");
    for i in lines.split(' ') {
        for j in lines.split(' ') {
            for k in lines.split(' ') {
                let combination = format!("{} {} {}", i, j, k);
                res = update_num(-1, combination.clone());
                println!("res after func: {} with combo: {}", res, combination.clone());
                res_sum.insert(res);
            }
        } 
    }
    res = res_sum.iter().sum();
  res
}

fn p_two() -> i32 {
    let lines = fs::read_to_string("day5.txt")
        .expect("File");
    let mut current: i32;
    let mut tested: HashSet<i32> = HashSet::new();
    let mut untested: Vec<i32> = Vec::new();
    untested.push(0);

    while !untested.is_empty() {
        current = untested.pop().unwrap();
        for i in lines.split(' ') {
            let temp = update_num(current, i.to_string());
            if !tested.contains(&temp) && temp < 10000 {
                untested.push(temp);
            }
        }
        tested.insert(current);
    }
    tested.iter().sum()
}
