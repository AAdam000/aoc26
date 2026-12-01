use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let fp = &args[1];

   
    let lines = fs::read_to_string(fp)
        .expect("Should have been able to read the file");

    println!("Result p1: {}", p_one(&lines));
    println!("Result p2: {}", p_two(&lines));
}

fn p_one(line: &str) -> i32 {
  0
}

fn p_two(line: &str) -> usize {
  0
}
