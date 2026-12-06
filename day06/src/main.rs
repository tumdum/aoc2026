use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::{collections::VecDeque, io::stdin};

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();

    let mut m: HashMap<i32, Vec<i32>> = Default::default();
    for line in &lines {
        let mut s = line.split('-');
        let f = s.next().unwrap().parse().unwrap();
        let rest = s.next().unwrap();
        let rest: Vec<i32> = rest.split(',').map(|s| s.parse().unwrap()).collect();
        for r in rest {
            m.entry(f).or_default().push(r);
            m.entry(r).or_default().push(f);
        }
    }

    let verts: HashSet<i32> = m.keys().copied().collect();

    let edge_len = verts.len().isqrt();
    let corners: HashMap<&i32, &Vec<i32>> = m.iter().filter(|(_, v)| v.len() == 2).collect();

    let corners: Vec<i32> = corners.keys().map(|k| **k).collect();
    let mut corner_paths: HashMap<(i32, i32), Vec<i32>> = Default::default();
    for c1 in &corners {
        for c2 in &corners {
            if c1 < c2 {
                let mut p = shortest_path(*c1, *c2, &m);
                if p.len() == edge_len {
                    corner_paths.insert((*c1, *c2), p.clone());
                    p.reverse();
                    corner_paths.insert((*c2, *c1), p.clone());
                }
            }
        }
    }

    for ((from1, to1), path1) in &corner_paths {
        for ((from2, to2), _path2) in &corner_paths {
            for ((from3, to3), path3) in &corner_paths {
                let mut arr = vec![from1, from2, from3, to3];
                arr.sort_unstable();
                arr.dedup();
                if arr.len() == 4 && to1 == from2 && to2 == from3 {
                    let m1 = path1[path1.len() / 2];
                    let m3 = path3[path3.len() / 2];
                    let mid_path = shortest_path(m1, m3, &m);
                    assert_eq!(edge_len, mid_path.len());
                    let mid_point = mid_path[mid_path.len() / 2];
                    if let Some((x, y)) =
                        assign_coords(*from1, *from2, *from3, *to3, edge_len as _, &m)
                    {
                        println!("{mid_point}");
                        println!("{x},{y}");
                        return;
                    }
                }
            }
        }
    }
    unreachable!()
}

fn assign_coords(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    edge_len: i64,
    m: &HashMap<i32, Vec<i32>>,
) -> Option<(i64, i64)> {
    let mut coords: HashMap<i32, (i64, i64)> = HashMap::default();
    /*
            ->
            ab
        a ....... b
        .         .
        .         .
        .         .
        .         .
        d.........c
            dc
    */
    coords.insert(a, (0, 0));
    coords.insert(b, (edge_len - 1, 0));
    coords.insert(c, (edge_len - 1, edge_len - 1));
    coords.insert(d, (0, edge_len - 1));

    let ab = shortest_path(a, b, m);
    let dc = shortest_path(d, c, m);

    for (x, (u, v)) in ab.iter().zip(dc.iter()).enumerate() {
        let uv = shortest_path(*u, *v, m);
        for (y, id) in uv.iter().enumerate() {
            coords.insert(*id, (x as _, y as _));
        }
    }

    let mut real = HashMap::default();
    real.insert(1, (47, 30));
    real.insert(2, (29, 59));
    real.insert(3, (56, 35));
    solve2(&coords, real)
}

fn solve2(
    coords: &HashMap<i32, (i64, i64)>,
    known: HashMap<i32, (i64, i64)>,
) -> Option<(i64, i64)> {
    let mut known: Vec<(i32, (i64, i64))> = known.into_iter().collect();
    known.sort_unstable();

    let mut my_known: HashMap<i32, (i64, i64)> = Default::default();
    let mut delta_known = HashMap::default();
    for (k, p1) in known.iter() {
        my_known.insert(*k, *coords.get(k).unwrap());
        for (j, p2) in known.iter() {
            if k < j {
                let d = (p2.0 - p1.0, p2.1 - p1.1);
                delta_known.insert((j, k), d);
            }
        }
    }

    let mut my_known_delta: HashMap<(i32, i32), (i64, i64)> = HashMap::default();
    let mut transforms: HashSet<(i64, i64)> = Default::default();
    for (k, p1) in my_known.iter() {
        for (j, p2) in my_known.iter() {
            if k < j {
                let d = (p2.0 - p1.0, p2.1 - p1.1);
                my_known_delta.insert((*j, *k), d);
                let (dx, dy) = d;
                let (dkx, dky) = delta_known.get(&(j, k)).unwrap();
                if dx != 0 && dy != 0 {
                    let trans = (dkx / dx, dky / dy);
                    transforms.insert(trans);
                }
            }
        }
    }
    if 1 != transforms.len() {
        return None;
    }
    let (tx, ty) = transforms.into_iter().next().unwrap();

    let transformed_coords: HashMap<i32, (i64, i64)> = coords
        .iter()
        .map(|(id, (x, y))| (*id, (x * tx, y * ty)))
        .collect();

    let mut offsets = HashSet::default();

    for (k, p1) in known.iter() {
        for (j, p2) in known.iter() {
            if k < j {
                let kd = (p2.0 - p1.0, p2.1 - p1.1);
                let m1 = transformed_coords.get(k).unwrap();
                let m2 = transformed_coords.get(j).unwrap();
                let md = (m2.0 - m1.0, m2.1 - m1.1);
                assert_eq!(kd, md);
                let dx = p2.0 - m2.0;
                let dy = p2.1 - m2.1;
                offsets.insert((dx, dy));
            }
        }
    }

    assert_eq!(offsets.len(), 1);
    let (dx, dy) = offsets.into_iter().next().unwrap();
    let transformed_and_offset_coords: HashMap<i32, (i64, i64)> = transformed_coords
        .into_iter()
        .map(|(id, (x, y))| (id, (x + dx, y + dy)))
        .collect();

    for (id, p) in known {
        assert_eq!(&p, transformed_and_offset_coords.get(&id).unwrap());
    }

    transformed_and_offset_coords.get(&2026).copied()
}

fn shortest_path(from: i32, to: i32, m: &HashMap<i32, Vec<i32>>) -> Vec<i32> {
    let mut seen: HashSet<i32> = Default::default();
    let mut prev: HashMap<i32, i32> = Default::default();
    let mut curr: VecDeque<i32> = Default::default();
    curr.push_back(from);

    while let Some(c) = curr.pop_front() {
        if !seen.insert(c) {
            continue;
        }

        if c == to {
            break;
        }
        if let Some(neighbours) = m.get(&c) {
            for n in neighbours {
                if !seen.contains(n) {
                    prev.insert(*n, c);
                    curr.push_back(*n);
                }
            }
        }
    }

    let mut path = vec![to];
    let mut current = to;
    loop {
        if let Some(p) = prev.get(&current) {
            path.push(*p);
            current = *p;
        } else {
            break;
        }
    }
    path.reverse();

    path
}
