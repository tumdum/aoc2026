use std::{collections::HashSet, io::stdin};

const COLS: &str = "roygbv";

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();

    let p1: usize = lines.iter().map(|s| solve(s).len()).sum();
    println!("{p1}");

    let barcode = lines.join("");
    println!("{}", solve(&barcode).len());
}

fn solve(input: &str) -> String {
    let s: Vec<char> = input.chars().collect();

    for l in 1..=s.len() {
        let chunks: Vec<_> = s.chunks(l).collect();
        if let Some(solution) = merge(&chunks) {
            return solution;
        }
    }
    todo!()
}

fn merge(chunks: &[&[char]]) -> Option<String> {
    let max_len = chunks.iter().map(|c| c.len()).max().unwrap();
    let mut ret = String::new();
    for i in 0..max_len {
        let mut letters: HashSet<char> = chunks
            .iter()
            .map(|c| c.get(i).copied().unwrap_or('?'))
            .collect();
        letters.remove(&'?');

        if letters.len() > 1 {
            return None;
        } else if letters.len() == 1 {
            ret.push(*letters.iter().next().unwrap());
        } else {
            ret.push(COLS.chars().next().unwrap());
        }
    }
    Some(ret)
}
