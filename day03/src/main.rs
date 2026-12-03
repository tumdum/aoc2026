use std::{
    collections::{BTreeSet, HashSet},
    io::stdin,
};

type P = (i32, i32);
type M = HashSet<P>;

fn squares(m: &M, p1: bool) -> usize {
    let mut ret: HashSet<_> = Default::default();
    for (x1, y1) in m {
        for (x2, y2) in m {
            let dx = x2 - x1;
            let dy = y2 - y1;

            if dx == 0 && dy == 0 {
                continue;
            }

            if (p1 && (dx == 0 || dy == 0)) || (!p1 && dx > 0) {
                if let Some(s) = has_square(m, (*x1, *y1), (dx, dy)) {
                    ret.insert(s);
                }
            }
        }
    }
    ret.len()
}

fn has_square(m: &M, (x, y): P, (dx, dy): (i32, i32)) -> Option<[P; 4]> {
    let p2 = (x + dx, y + dy);

    if !m.contains(&p2) {
        return None;
    }

    let p3 = (x - dy, y + dx);

    if !m.contains(&p3) {
        return None;
    }

    let p4 = (p3.0 + dx, p3.1 + dy);

    if m.contains(&p4) {
        let mut s = [(x, y), p2, p3, p4];
        s.sort_unstable();
        return Some(s);
    }
    None
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();

    let mut m = M::default();
    let (h, w) = (lines.len(), lines[0].len());
    for y in 0..h {
        for x in 0..w {
            let c = lines[y].chars().nth(x).unwrap();
            if c == '#' {
                m.insert((x.try_into().unwrap(), y.try_into().unwrap()));
            }
        }
    }

    let p2 = squares(&m, true);
    println!("{p2}");
    let p2 = squares(&m, false);
    println!("{p2}");
}
