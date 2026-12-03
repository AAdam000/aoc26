use std::collections::HashSet;
use std::fs::File;
use std::io::{prelude::*, BufReader};

fn main() {
    println!("Result p1: {}", p_one());
    println!("Result p2: {}", p_two());
}

fn get_trees() -> HashSet<(isize, isize)> {
    let mut trees: HashSet<(isize, isize)> = HashSet::new();
    let file = File::open("day3.txt")
        .expect("file content");

    let reader = BufReader::new(file);
    
    for (i, s) in reader.lines().enumerate() {
        for (j, c) in s.unwrap().chars().enumerate() {
            if c == '#' {
                trees.insert((i as isize, j as isize));
            }
        }
    }
    trees
}

fn p_one() -> usize {
    let mut res: usize = 0;
    let trees: HashSet<(isize, isize)> = get_trees();
    let mut pairs: Vec<((isize, isize), (isize, isize))> = Vec::new();
    for i in &trees {
        for j in &trees {
            if j.0 > i.0 && j.1 > i.1 && j.0 - i.0 == j.1 - i.1 {
                pairs.push(((i.0, i.1),(j.0, j.1)));
            }
        }
    }

    for (i, j) in &pairs {
        if trees.contains(&(i.0, j.1)) && trees.contains(&(j.0, i.1)) {
            res += 1;
        }
    }
  res
}

fn p_two() -> usize {
    let mut res: usize = 0;
    let trees: HashSet<(isize, isize)> = get_trees();
    for i in &trees {
        for j in &trees {
            if i != j && i.0 <= j.0 && i.1 < j.1 {
                let x_diff: isize = j.1 - i.1;
                let y_diff: isize = j.0 - i.0;
                let p1 = (i.0 + y_diff, i.1 + x_diff);
                let p2 = (p1.0 + x_diff, p1.1 - y_diff);
                let p3 = (p2.0 - y_diff, p2.1 - x_diff);
                if trees.contains(&p2) && trees.contains(&p3) {
                    res += 1;
                }
            }
        }
    }
  res
}
