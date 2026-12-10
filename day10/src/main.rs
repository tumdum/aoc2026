use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    io::stdin,
};

const D: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

type P = (i64, i64);
type Map = Vec<Vec<char>>;

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let maps: Vec<&[String]> = lines.split(|l| l.is_empty()).collect();
    let maps: Vec<Map> = maps
        .into_iter()
        .map(|m| m.into_iter().map(|l| l.chars().collect()).collect())
        .collect();

    let shortest: Vec<_> = maps.iter().map(|m| all_shortest_paths(m)).collect();

    let p1: u64 = shortest
        .iter()
        .map(|(shortest, pairs)| {
            pairs
                .iter()
                .map(|(from, _to)| *shortest.get(from).unwrap() as u64)
                .sum::<u64>()
        })
        .product();

    println!("{p1}");

    let mut p2 = vec![];
    for i in 0..maps.len() {
        p2.push(solve_p2(&maps[i], &shortest[i].0, &shortest[i].1).unwrap());
    }
    let p2: u64 = p2.into_iter().map(|v| v as u64).product();
    println!("{p2}");
}

type State = Vec<P>;

fn update(m: &Map, s: &State, (dx, dy): P) -> State {
    let mut ret = State::default();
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

fn all_shortest_paths(m: &Map) -> (HashMap<P, usize>, HashMap<P, P>) {
    let mut shortest: HashMap<P, usize> = Default::default();
    let mut starts: HashMap<P, P> = Default::default();
    let (w, h) = (m[0].len(), m.len());

    let mut shelters: Vec<P> = vec![];
    for y in 0..h {
        for x in 0..w {
            let p = (x.try_into().unwrap(), y.try_into().unwrap());
            let t = get(m, p);
            if t == 'S' {
                shelters.push(p);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let from = (x.try_into().unwrap(), y.try_into().unwrap());
            let t = get(m, from);
            if t == '#' {
                continue;
            }
            for s in &shelters {
                if let Some(d) = find_path_len(m, from, *s) {
                    shortest.insert(from, d);
                    if t == '@' {
                        starts.insert(from, *s);
                    }
                    break;
                }
            }
        }
    }
    (shortest, starts)
}

fn minimum_needed(robots: &State, shortest: &HashMap<P, usize>) -> usize {
    *robots
        .iter()
        .map(|p| shortest.get(p).unwrap())
        .max()
        .unwrap()
}

fn solve_p2(m: &Map, shortest: &HashMap<P, usize>, pairs: &HashMap<P, P>) -> Option<usize> {
    debug_assert!(pairs.keys().all(|p| get(m, *p) == '@'));
    debug_assert!(pairs.values().all(|p| get(m, *p) == 'S'));

    let mut seen_robots: HashSet<State> = HashSet::default();
    let mut todo: BinaryHeap<(Reverse<usize>, Reverse<usize>, State)> = Default::default();

    let robots: State = pairs.keys().copied().collect();
    let shelters: State = pairs.values().copied().collect();

    todo.push((
        Reverse(minimum_needed(&robots, &shortest)),
        Reverse(0),
        robots.clone(),
    ));
    seen_robots.insert(robots);

    while let Some((Reverse(_), Reverse(d), p)) = todo.pop() {
        if p == shelters {
            return Some(d);
        }

        for (dx, dy) in D {
            let n = update(m, &p, (dx, dy));
            if !seen_robots.contains(&n) {
                todo.push((
                    Reverse(d + 1 + minimum_needed(&n, &shortest)),
                    Reverse(d + 1),
                    n.clone(),
                ));
                seen_robots.insert(n);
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
