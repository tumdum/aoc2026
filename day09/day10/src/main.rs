use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::stdin,
};

use smallvec::SmallVec;

const D: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

type P = (i16, i16);
type Map = Vec<Vec<char>>;

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let maps: Vec<&[String]> = lines.split(|l| l.is_empty()).collect();
    let maps: Vec<Map> = maps
        .into_iter()
        .map(|m| m.into_iter().map(|l| l.chars().collect()).collect())
        .collect();

    maps.iter().for_each(print);

    let lens_and_pairs: Vec<(usize, HashMap<P, P>)> =
        maps.iter().map(|m| find_path_lens_p1(m)).collect();
    let p1: usize = lens_and_pairs.iter().map(|(l, _)| *l).product();
    println!("{p1}");

    dbg!(
        lens_and_pairs
            .iter()
            .map(|(_, p)| p.len())
            .collect::<Vec<_>>()
    );

    let mut p2 = vec![];
    for i in 0..maps.len() {
        p2.push(dbg!(solve2(&maps[i], &lens_and_pairs[i].1)).unwrap());
    }
    let p2: u64 = p2.into_iter().map(|v| v as u64).product();
}

type State = SmallVec<[P; 12]>;

fn update(m: &Map, s: &State, (dx, dy): P) -> State {
    use smallvec::smallvec;
    let mut ret = smallvec![];
    for (x, y) in s {
        let n = (x + dx, y + dy);
        if get(m, n) == '#' {
            ret.push((*x, *y));
        } else {
            ret.push(n);
        }
    }
    ret
}

fn solve2(m: &Map, pairs: &HashMap<P, P>) -> Option<usize> {
    debug_assert!(pairs.keys().all(|p| get(m, *p) == '@'));
    debug_assert!(pairs.values().all(|p| get(m, *p) == 'S'));

    let mut seen: HashSet<State> = HashSet::default();
    let mut todo: VecDeque<(State, usize)> = VecDeque::new();
    let from: State = pairs.keys().copied().collect();
    assert!(!from.spilled());
    let to: State = pairs.values().copied().collect();
    assert!(!to.spilled());
    todo.push_back((from, 0));

    while let Some((p, d)) = todo.pop_front() {
        if p == to {
            return Some(d);
        }
        seen.insert(p.clone());

        for (dx, dy) in D {
            let n = update(m, &p, (dx, dy));
            if !seen.contains(&n) {
                todo.push_back((n, d + 1));
            }
        }
    }

    None
}

fn get(m: &Map, (x, y): P) -> char {
    let (x, y): (usize, usize) = (x.try_into().unwrap(), y.try_into().unwrap());
    m[y][x]
}

fn find_path_len(m: &Map, from: P, to: P) -> Option<usize> {
    // bfs
    debug_assert_eq!('@', get(m, from));
    debug_assert_eq!('S', get(m, to));

    let mut seen: HashSet<P> = HashSet::default();
    let mut todo: VecDeque<(P, usize)> = VecDeque::new();
    todo.push_back((from, 0));

    while let Some((p, d)) = todo.pop_front() {
        if p == to {
            return Some(d);
        }
        seen.insert(p);

        for (dx, dy) in D {
            let n = (p.0 + dx, p.1 + dy);
            if !seen.contains(&n) && get(m, n) != '#' {
                todo.push_back((n, d + 1));
            }
        }
    }
    None
}

fn find_path_lens_p1(m: &Map) -> (usize, HashMap<P, P>) {
    let mut pairs: HashMap<P, P> = HashMap::new();
    let (w, h) = (m[0].len(), m.len());
    let mut starts = HashSet::new();
    let mut ends = HashSet::new();
    for y in 0..h {
        for x in 0..w {
            let (x, y): (i16, i16) = (x.try_into().unwrap(), y.try_into().unwrap());
            if get(m, (x, y)) == '@' {
                starts.insert((x, y));
            }
            if get(m, (x, y)) == 'S' {
                ends.insert((x, y));
            }
        }
    }

    let mut total = 0;
    for from in starts {
        let lens: Vec<(usize, P, P)> = ends
            .iter()
            .flat_map(|to| find_path_len(m, from, *to).map(|l| (l, from, *to)))
            .collect();
        assert_eq!(lens.len(), 1);
        total += lens[0].0;
        pairs.insert(from, lens[0].2);
    }
    (total, pairs)
}

fn print(m: &Map) {
    for l in m {
        let s: String = l.into_iter().collect();
        println!("{s}");
    }
}
