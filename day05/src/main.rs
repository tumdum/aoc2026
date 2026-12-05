use std::{collections::HashSet, io::stdin};

#[derive(Debug, PartialEq, Eq)]
enum Op {
    Add(i64),
    Mul(i64),
    Div(i64),
    Rep(char, String),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, n: i64) -> i64 {
        match self {
            Op::Add(v) => {
                if n == 0 {
                    return *v;
                }
                let s = format!("{n}{v}").parse().unwrap();
                return s;
            }
            Op::Mul(v) => {
                return n * v;
            }
            Op::Div(v) => {
                return n / v;
            }
            Op::Rep(from, to) => {
                let s = n.to_string();
                let s = s.replace(*from, to);
                return s.parse().unwrap();
            }
            Op::Oct => {
                let s = format!("{n:o}");
                return s.parse().unwrap();
            }
            Op::Bksp => {
                let s = n.to_string();
                let l = s.len();
                let s: String = s.chars().take(l - 1).collect();
                if s.is_empty() {
                    return 0;
                }
                return s.parse().unwrap();
            }
        }
    }
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let prog = parse(&lines[0]);
    let values = bfs(&prog, 3);
    let p1: i64 = values.into_iter().sum();
    println!("{p1}");
    let values = bfs2(&prog);
    let p2: i64 = values.into_iter().sum();
    println!("{p2}");
}

fn parse(s: &str) -> Vec<Op> {
    fn aux(s: &str) -> Op {
        let s = s.replace('[', "").replace(']', "");

        if s.starts_with("*") {
            let s = s.replace('*', "");
            return Op::Mul(s.parse().unwrap());
        } else if s.starts_with("/") {
            let s = s.replace('/', "");
            return Op::Div(s.parse().unwrap());
        } else if s.contains("->") {
            let from = s.chars().next().unwrap();
            let to = s.chars().last().unwrap();
            return Op::Rep(from, to.to_string());
        } else if s == "oct" {
            return Op::Oct;
        } else if s == "bksp" {
            return Op::Bksp;
        }
        Op::Add(s.parse().unwrap())
    }
    let s: Vec<&str> = s.split_whitespace().collect();
    s.into_iter().map(aux).collect()
}

fn bfs(ops: &[Op], depth: usize) -> HashSet<i64> {
    let mut all: HashSet<i64> = HashSet::default();
    let mut current = HashSet::default();
    current.insert(0);
    all.insert(0);
    for _ in 0..depth {
        let mut next: HashSet<i64> = HashSet::default();
        for c in current {
            for op in ops {
                let n = op.apply(c);
                next.insert(n);
                all.insert(n);
            }
        }
        current = next;
    }
    all
}

fn bfs2(ops: &[Op]) -> HashSet<i64> {
    let mut all: HashSet<i64> = HashSet::default();
    let mut current = HashSet::default();
    current.insert(0);
    all.insert(0);
    loop {
        let all_size = all.len();
        let mut next: HashSet<i64> = HashSet::default();
        for c in current {
            for op in ops {
                let n = op.apply(c);
                if n > 9999 {
                    continue;
                }
                next.insert(n);
                all.insert(n);
            }
        }
        if all_size == all.len() {
            break;
        }
        current = next;
    }
    all
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn test_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let output = parse(&input);
        dbg!(&output);
        let results: BTreeSet<i64> = bfs(&output, 3).into_iter().collect();
        dbg!(&results);
        assert_eq!(4268i64, results.into_iter().sum());
    }
}
