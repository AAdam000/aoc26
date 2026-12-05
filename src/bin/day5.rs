use std::collections::HashSet;
use std::fs;
fn main() {
    println!("Result p1: {}", p_one());
    println!("Reuslt p2: {}", p_two());
}

fn replace_chars(res: i32, tok: &str) -> i32 {
    let from = tok.chars().nth(1).unwrap();
    let to = tok.chars().nth(4).unwrap();
    res.to_string()
        .replace(from, &to.to_string())
        .parse()
        .unwrap()
}

fn update_num(mut res: i32, combination: String) -> i32 {
    res = res.max(0);
    for tok in combination.split(' ') {
        res = match tok {
            t if t.contains("->") => replace_chars(res, t),
            t if t.contains("bksp") => res / 10,
            t if t.contains("*") => res * tok.chars().nth(2).unwrap().to_digit(10).unwrap() as i32,
            t if t.contains("/") => res / tok.chars().nth(2).unwrap().to_digit(10).unwrap() as i32,
            t if t.contains("oct") => format!("{:o}", res).parse().unwrap(),
            _ => res * 10 + tok.chars().nth(1).unwrap().to_digit(10).unwrap() as i32,
        };
    }
    res
}
    
fn p_one() -> i32 {
    let mut res_sum: HashSet<i32> = HashSet::new();
    let lines = fs::read_to_string("day5.txt")
        .expect("File");
    for i in lines.split(' ') {
        for j in lines.split(' ') {
            for k in lines.split(' ') {
                let combination = format!("{} {} {}", i, j, k);
                let res = update_num(-1, combination.clone());
                res_sum.insert(res);
            }
        } 
    }
    res_sum.iter().sum()
}

fn p_two() -> i32 {
    let lines = fs::read_to_string("day5.txt")
        .expect("File");
    let mut tested: HashSet<i32> = HashSet::new();
    let mut untested: Vec<i32> = Vec::new();
    untested.push(0);

    while !untested.is_empty() {
        let current = untested.pop().unwrap();
        tested.insert(current);
        for i in lines.split(' ') {
            let temp = update_num(current, i.to_string());
            if !tested.contains(&temp) && temp < 10000 {
                untested.push(temp);
                tested.insert(temp);
            }
        }
    }
    tested.iter().sum()
}
