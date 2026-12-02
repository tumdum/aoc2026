use std::io::stdin;

const PAT: &[u8] = b"roygbv";
const ORDER: &[u8] = b"rvbgyo";

fn step(mut p: usize, target: u8) -> (usize, usize) {
    if PAT[p] == target {
        return (p, PAT.len());
    }
    let mut ret = 0;
    while PAT[p] != target {
        p = (p + 1) % PAT.len();
        ret += 1;
    }

    debug_assert_eq!(PAT[p], target);
    (p, ret)
}

fn run_prog(prog: &[u8]) -> usize {
    let mut pos = 0;
    let mut total = 0;
    for c in prog {
        let (next_pos, dist) = step(pos, *c);
        total += dist;
        pos = next_pos;
    }
    total
}

fn main() {
    let lines: Result<Vec<_>, _> = stdin().lines().collect();
    let prog = lines.unwrap();
    let mut prog = prog[0].trim().as_bytes().to_vec();

    println!("{}", run_prog(&prog));

    prog.sort_unstable_by_key(|b| ORDER.iter().position(|v| v == b));
    println!("{}", run_prog(&prog));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_step() {
        assert_eq!(step(0, b'o').1, 1);
        assert_eq!(step(0, b'y').1, 2);
        assert_eq!(step(0, b'g').1, 3);
        assert_eq!(step(0, b'b').1, 4);
        assert_eq!(step(0, b'v').1, 5);
        assert_eq!(step(0, b'r').1, 6);
    }

    #[test]
    fn test_run_prog() {
        assert_eq!(run_prog(b"obbvb"), 16);
        assert_eq!(run_prog(b"roygbv"), 11);
        assert_eq!(run_prog(b"vbgyor"), 30);
        assert_eq!(run_prog(b"vvvvvv"), 35);
    }
}
