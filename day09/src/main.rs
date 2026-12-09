use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{BufRead, BufReader, stdin},
    sync::LazyLock,
};

type P = (i64, i64);

const N: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const COST: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    let mut ret = HashMap::default();
    ret.insert('|', 2);
    ret.insert('-', 3);
    ret.insert('F', 5);
    ret.insert('7', 7);
    ret.insert('L', 11);
    ret.insert('J', 13);
    ret
});

// maps trace to connected tiles
const CONN: LazyLock<HashMap<char, [P; 2]>> = LazyLock::new(|| {
    let mut ret = HashMap::default();
    ret.insert('|', [(0, 1), (0, -1)]);
    ret.insert('-', [(1, 0), (-1, 0)]);
    ret.insert('F', [(0, 1), (1, 0)]);
    ret.insert('7', [(0, 1), (-1, 0)]);
    ret.insert('L', [(0, -1), (1, 0)]);
    ret.insert('J', [(0, -1), (-1, 0)]);
    ret
});
fn parse(stdin: impl BufRead) -> Vec<Vec<char>> {
    let lines: Result<Vec<String>, _> = stdin.lines().collect();
    dbg!(&lines);
    let lines: Vec<Vec<char>> = lines
        .unwrap()
        .into_iter()
        .map(|l| l.chars().collect())
        .collect();
    lines
}

fn tile_cost(t: char, (x, y): P) -> usize {
    let tc = COST[&t];

    tc * (1 + y as usize + x as usize * 1000)
}

fn cost(m: &[Vec<char>]) -> usize {
    let (w, h) = (m[0].len(), m.len());

    let mut s = 0;
    for y in 0..h {
        for x in 0..w {
            let c = m[y][x];
            if c == '#' || c == '.' {
                continue;
            }
            s += tile_cost(c, (x as _, y as _));
        }
    }
    s
}

fn conflicts_with_any(m: &[Vec<char>], (x, y): P, c: char) -> bool {
    if c == '.' || c == '#' {
        return false;
    }

    let (w, h) = (m[0].len(), m.len());
    let connects: Vec<P> = CONN[&c].iter().map(|(dx, dy)| (x + dx, y + dy)).collect();
    // println!("connects: {connects:?}");
    let other: Vec<P> = N
        .into_iter()
        .map(|(dx, dy)| (x + dx, y + dy))
        .filter(|p| !connects.contains(&p))
        .filter(|(x, y)| *x >= 0 && *y >= 0 && *x < w as i64 && *y < h as i64)
        .filter(|(x, y)| m[*y as usize][*x as usize] != '.' && m[*y as usize][*x as usize] != '#')
        .collect();

    // println!("other: {other:?}");
    for (ox, oy) in other {
        let o = m[oy as usize][ox as usize];
        if o == '.' || o == '#' {
            continue;
        }
        for (dox, doy) in CONN[&o] {
            let (cx, cy) = (ox + dox, oy + doy);
            if cx == x && cy == y {
                return true;
            }
        }
    }

    false
}

fn is_ok(m: &[Vec<char>], (x, y): P, c: char) -> bool {
    let (w, h) = (m[0].len(), m.len());
    let offsets = CONN[&c];
    // println!(
    //     "is_ok ({x},{y}) for char {c}, offsets {:?} ({w}x{h})?",
    //     offsets
    // );
    let mut ok = 0;
    'out: for (dx, dy) in offsets {
        let (cx, cy) = (x + dx, y + dy);
        // println!("\ttrying ({cx},{cy})");
        if cx < 0 || cy < 0 || cx >= w as i64 || cy >= h as i64 {
            // println!("\t{c} leads to ({cx},{cy}) which is out of bounds");
            return false;
        }
        let cand = m[cy as usize][cx as usize];
        if cand == '.' {
            // println!("\t({cx},{cy}) is {cand} so ok");
            ok += 1;
            continue;
        }
        if cand == '#' {
            continue;
        }
        let mut found = false;
        // println!("\twill check {:?}", CONN[&cand]);
        for (cdx, cdy) in CONN[&cand] {
            let (ox, oy) = (cx + cdx, cy + cdy);
            // println!("\t\t final check ({x},{y}) -> ({cx},{cy}) -> ({ox},{oy})");
            if x == ox && y == oy {
                found = true;
                break;
            }
        }
        if found {
            ok += 1;
            continue;
        }
    }
    ok == 2
}

fn possible(m: &[Vec<char>], (x, y): P) -> Vec<char> {
    let mut ret = vec![];
    for c in COST.keys() {
        if is_ok(m, (x, y), *c) && !conflicts_with_any(m, (x, y), *c) {
            ret.push(*c);
        }
    }
    ret
}

fn one_step(m: &[Vec<char>]) -> Option<Vec<Vec<char>>> {
    let mut ret = m.to_vec();

    let (w, h) = (m[0].len(), m.len());
    for y in 0..h {
        for x in 0..w {
            let t = ret[y][x];
            if t == '.' {
                let p = possible(&ret, (x as _, y as _));
                if p.len() == 1 {
                    ret[y][x] = p[0];
                }
            }
        }
    }

    if ret == m { None } else { Some(ret) }
}

fn grow_unknown(m: &[Vec<char>], start: P) -> HashSet<P> {
    let (w, h) = (m[0].len(), m.len());
    let mut ret = HashSet::new();

    let mut todo = VecDeque::new();
    todo.push_back(start);

    while let Some(p) = todo.pop_front() {
        assert_eq!('.', m[p.1 as usize][p.0 as usize]);
        if ret.contains(&p) {
            continue;
        }
        ret.insert(p);
        let (x, y) = p;
        for (dx, dy) in N {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                continue;
            }
            if '.' == m[ny as usize][nx as usize] {
                todo.push_back((nx, ny));
            }
        }
    }

    ret
}

fn all_unsolved_subsets(m: &[Vec<char>]) -> Vec<HashSet<P>> {
    let (w, h) = (m[0].len(), m.len());
    let mut ret = vec![];
    let mut seen: HashSet<P> = HashSet::new();

    for y in 0..h {
        for x in 0..w {
            let t = m[y][x];
            if t == '.' && !seen.contains(&(x as i64, y as i64)) {
                let subset = grow_unknown(m, (x as _, y as _));
                seen.extend(subset.iter());
                ret.push(subset);
            }
        }
    }
    ret
}

fn main() {
    let m = parse(BufReader::new(stdin()));

    print(&m);

    let mut current = m.clone();

    let mut cnt = 0;
    loop {
        cnt += 1;
        if let Some(next) = one_step(&current) {
            current = next;
            if cnt % 1000 == 0 {
                println!("step {cnt}");
            }
            // print(&current);
        } else {
            break;
        }
    }

    print(&current);
    let size: usize = current
        .iter()
        .map(|l| l.iter().filter(|c| **c == '.').count())
        .sum();
    println!("{} (unsolved: {size})", cost(&current));

    let unsolved = all_unsolved_subsets(&current);
    let mut unsolved: Vec<_> = unsolved.iter().cloned().collect();
    unsolved.sort_unstable_by_key(|s| s.len());
    println!("unsolved sizes: {unsolved:?}");

    let problems = unsolved.len();
    for (i, points) in unsolved.into_iter().enumerate() {
        println!("{i:4}/{problems:4} problem size: {}", points.len());
        let solutions_i: HashSet<Vec<Vec<char>>> =
            find_solutions(&current, &points).into_iter().collect();
        println!("{i:4}/{problems:4} solutions: {}", solutions_i.len());
    }
}

fn find_solutions(m: &[Vec<char>], points: &HashSet<P>) -> Vec<Vec<Vec<char>>> {
    let mut ret = vec![];
    // if points.is_empty() {
    //     println!("solution:");
    //     print(m);
    //     return;
    // }
    let p = points.iter().next().cloned().unwrap();
    for cand in possible(m, p) {
        let mut new = m.to_vec();
        new[p.1 as usize][p.0 as usize] = cand;
        let mut new_points = points.clone();
        new_points.remove(&p);
        if new_points.is_empty() {
            ret.push(new);
        } else {
            if let Some(simplified) = one_step(&new) {
                let new_points: HashSet<P> = new_points
                    .into_iter()
                    .filter(|(x, y)| simplified[*y as usize][*x as usize] == '.')
                    .collect();
                if new_points.is_empty() {
                    ret.push(simplified);
                } else {
                    let sub = find_solutions(&simplified, &new_points);
                    ret.extend_from_slice(&sub);
                }
            } else {
                let sub = find_solutions(&new, &new_points);
                ret.extend_from_slice(&sub);
            }
        }
    }
    ret
}

#[test]
fn test_tile_cost() {
    assert_eq!(13, tile_cost('J', (0, 0)));
}

#[test]
fn test_cost() {
    let input = r#"F-7
|#|
L-J"#;
    let m = parse(BufReader::new(input.as_bytes()));

    assert_eq!(50104, cost(&m));
}

#[test]
fn test_cost2() {
    let input = r#"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"#;
    let m = parse(BufReader::new(input.as_bytes()));

    assert_eq!(1853455, cost(&m));
}

fn print(m: &[Vec<char>]) {
    let (w, h) = (m[0].len(), m.len());

    println!("     0123456789");
    for y in 0..h {
        print!("{y:3}  ");
        for x in 0..w {
            print!("{}", m[y][x]);
        }
        println!();
    }
}

#[test]
fn test_possible() {
    let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;
    let m = parse(BufReader::new(input.as_bytes()));

    assert_eq!(vec!['F'], possible(&m, (0, 0)));
    assert_eq!(vec!['7'], possible(&m, (5, 0)));

    assert_eq!(vec!['J'], possible(&m, (5, 5)));
    assert_eq!(vec!['L'], possible(&m, (0, 5)));

    assert_eq!(vec!['L'], possible(&m, (4, 5)));
    assert_eq!(vec!['J'], possible(&m, (2, 5)));
    assert_eq!(vec!['L'], possible(&m, (4, 5)));

    assert!(!is_ok(&m, (4, 3), '-'));
    println!("\n=== marker ===\n");
    print(&m);
    let tmp = possible(&m, (4, 3));
    assert!(vec!['|', 'L'] == tmp || vec!['L', '|'] == tmp);
}

#[test]
fn test_grow() {
    let input = r#"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"#;
    let m = parse(BufReader::new(input.as_bytes()));
    print(&m);

    let sizes: HashSet<usize> = all_unsolved_subsets(&m)
        .into_iter()
        .map(|s| s.len())
        .collect();
    let expecetd: HashSet<usize> = [23, 9].into_iter().collect();
    assert_eq!(expecetd, sizes);
}
