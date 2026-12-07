use std::collections::{BTreeMap, HashSet};
use std::io::stdin;

type P = (f64, f64);

#[derive(Debug, Clone)]
enum Instr {
    At(P),
    From(String, P),
    Between(String, String),
}

fn parse(s: &str) -> (String, Instr) {
    if s.contains(" is at ") {
        let s: Vec<&str> = s.split_whitespace().collect();
        let name = s[0].to_owned();
        let coords = s.last().unwrap();
        let mut coords = coords.split(',');
        let x: f64 = coords.next().unwrap().replace("+", "").parse().unwrap();
        let y: f64 = coords.next().unwrap().replace("+", "").parse().unwrap();
        return (name, Instr::At((x, y)));
    } else if s.contains(" from ") {
        let s: Vec<&str> = s.split_whitespace().collect();
        let name = s[0].to_owned();
        let mut coords = s[2].split(',');
        let x: f64 = coords.next().unwrap().replace("+", "").parse().unwrap();
        let y: f64 = coords.next().unwrap().replace("+", "").parse().unwrap();
        let from: String = (*s.last().unwrap()).to_owned();
        return (name, Instr::From(from, (x, y)));
    } else if s.contains(" between ") {
        let s: Vec<&str> = s.split_whitespace().collect();
        let name = s[0].to_owned();
        let from = s[3].to_owned();
        let to = s[5].to_owned();
        return (name, Instr::Between(from, to));
    } else {
        unreachable!()
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Equ {
    elems: BTreeMap<String, f64>,
    rhs: P,
}

impl Equ {
    // name = instr
    fn new(name: &str, instr: Instr) -> Self {
        let mut ret = Equ {
            elems: Default::default(),
            rhs: (0.0, 0.0),
        };
        match instr {
            Instr::At(p) => {
                ret.elems.insert(name.to_owned(), 1.0);
                ret.rhs = p;
                return ret;
            }
            Instr::From(other, offset) => {
                // name = other + offset
                // name - other = offset
                // 1      -1    = offset
                ret.elems.insert(name.to_owned(), 1.0);
                ret.elems.insert(other.to_owned(), -1.0);
                ret.rhs = offset;
                return ret;
            }
            Instr::Between(a, b) => {
                // a -> name -> b
                // a + x == name
                // b - x == name => b - name = x
                // a + b - name = name
                // a + b - 2name = 0
                ret.elems.insert(name.to_owned(), -2.0);
                ret.elems.insert(a.to_owned(), 1.0);
                ret.elems.insert(b.to_owned(), 1.0);
                return ret;
            }
        }
    }

    fn simplify(&mut self, name: &str, value: P) {
        if self.elems.len() == 1 {
            return;
        }
        if let Some(coefficient) = self.elems.remove(name) {
            self.rhs.0 -= coefficient * value.0;
            self.rhs.1 -= coefficient * value.1;
        }
    }

    fn simplify_one(&mut self) {
        assert_eq!(1, self.elems.len());
        let (_name, f) = self.elems.iter_mut().next().unwrap();
        if *f != 1.0 {
            self.rhs.0 /= *f;
            self.rhs.1 /= *f;
            *f = 1.0;
        }
    }

    fn eliminate(&mut self, to_eliminate: &str, pivot: &Equ) {
        assert!(pivot.elems.contains_key(to_eliminate));
        assert!(self.elems.contains_key(to_eliminate));
        let factor = self.elems.get(to_eliminate).unwrap() / pivot.elems.get(to_eliminate).unwrap();

        self.rhs.0 = self.rhs.0 - (factor * pivot.rhs.0);
        self.rhs.1 = self.rhs.1 - (factor * pivot.rhs.1);

        self.elems.remove(to_eliminate);
        for (pn, pv) in &pivot.elems {
            let exist = self.elems.get(pn).copied().unwrap_or(0.0);
            let finalv = exist - pv * factor;
            if pn != to_eliminate {
                self.elems.insert(pn.to_owned(), finalv);
            }
        }
        self.elems.retain(|_, v| *v != 0.0);
    }

    fn names(&self) -> Vec<String> {
        self.elems.keys().cloned().collect()
    }
}

fn solve_eqs(needle: &str, mut eqs: Vec<Equ>) -> (i64, i64) {
    let mut all_names: HashSet<String> = eqs.iter().flat_map(|eqs| eqs.names()).collect();
    all_names.remove(needle);

    'out: loop {
        eqs.retain(|row| !row.elems.is_empty());
        let mut singles: Vec<Equ> = eqs.iter().filter(|e| e.elems.len() == 1).cloned().collect();
        for eqs in &mut singles {
            eqs.simplify_one();
            if let Some(_) = eqs.elems.get(needle) {
                return (eqs.rhs.0 as _, eqs.rhs.1 as _);
            }
        }

        let mut many: Vec<Equ> = eqs.iter().filter(|e| e.elems.len() != 1).cloned().collect();

        for eqs in &mut many {
            for single in &singles {
                let name = single.elems.iter().next().unwrap().0;
                let rhs = single.rhs;
                eqs.simplify(name, rhs);
            }
        }

        let mut all: Vec<_> = singles.clone();
        all.extend_from_slice(&many);
        let singles_next: Vec<Equ> = all.iter().filter(|e| e.elems.len() == 1).cloned().collect();
        if singles.len() == singles_next.len() {
            for to_eliminate in &all_names {
                for (idx, pivot) in all.iter().enumerate() {
                    if pivot.elems.contains_key(to_eliminate) {
                        let mut new_all = all.clone();
                        new_all.remove(idx);
                        for e in &mut new_all {
                            if e.elems.contains_key(to_eliminate) {
                                e.eliminate(to_eliminate, pivot);
                            }
                        }
                        eqs = new_all;
                        continue 'out;
                    }
                }
            }
            panic!();
        }
        eqs = all;
    }
}

fn main() {
    let rules = stdin()
        .lines()
        .map(|line| line.map(|s| parse(&s)))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    let eqs: Vec<_> = rules
        .into_iter()
        .map(|(n, i)| Equ::new(&n, i.clone()))
        .collect();

    println!("{:?}", solve_eqs("SHOVEL", eqs.clone()));
    println!("{:?}", solve_eqs("X", eqs));
}

#[test]
fn simplify_1() {
    // X = (42, 1337)
    let p = (42.0, 1337.0);
    let e = Equ::new("X", Instr::At(p));
    let mut c = e.clone();
    c.simplify("X", P::default());
    assert_eq!(c, e);

    let mut c = e;
    *c.elems.get_mut("X").unwrap() = -2.0;
    println!("c: {c:?}");
    c.simplify_one();
    let e = Equ::new("X", Instr::At((-21.0, -668.5)));
    assert_eq!(c, e);
}

#[test]
fn simplify_2() {
    // X = Y - (42,1337)
    // X - Y = (-42,-1337)
    let p = (-42.0, -1337.0);
    let e = Equ::new("X", Instr::From("Y".to_owned(), p));
    assert_eq!(e.rhs, (-42.0, -1337.0));
    let mut c = e.clone();
    // X - (77,-33) = (-42,-1337)
    // X + (-77,33) = (-42,-1337)
    // X = (-42,-1337) - (-77,33)
    // X = (-42,-1337) + (77,-33)
    // X = (35, -1370)
    c.simplify("Y", (77.0, -33.0));
    assert_eq!(c.rhs, (35.0, -1370.0), "e {e:?}, c: {c:?}");
    assert_eq!(1, c.elems.len());
    assert_eq!(1.0, *c.elems.get("X").unwrap());
}

#[test]
fn simplify_3() {
    // X = Y - (42,1337)
    // X - Y = (-42,-1337)
    let p = (-42.0, -1337.0);
    let e = Equ::new("X", Instr::From("Y".to_owned(), p));
    assert_eq!(e.rhs, (-42.0, -1337.0));
    let mut c = e.clone();
    // (77,-33) - Y = (-42,-1337)
    // -Y = (-42,-1337) + (-77,33)
    // -Y = (-119,-1304)
    c.simplify("X", (77.0, -33.0));
    assert_eq!(c.rhs, (-119.0, -1304.0), "e {e:?}, c: {c:?}");
    assert_eq!(1, c.elems.len());
    assert_eq!(-1.0, *c.elems.get("Y").unwrap());
}

#[test]
fn simplify_4() {
    let mut e = Equ::new("X", Instr::Between("A".to_owned(), "B".to_owned()));
    e.simplify("X", (7.0, -3.0));

    // A + B = 2 * X
    assert_eq!(e.rhs, (14.0, -6.0));
    assert_eq!(
        e.elems,
        BTreeMap::from([("A".into(), 1.0), ("B".into(), 1.0)])
    );
}

#[test]
fn simplify_5() {
    for (known, remaining) in [("A", "B"), ("B", "A")] {
        let mut e = Equ::new("X", Instr::Between("A".to_owned(), "B".to_owned()));
        e.simplify(known, (7.0, -3.0));

        assert_eq!(e.rhs, (-7.0, 3.0));
        assert_eq!(
            e.elems,
            BTreeMap::from([(remaining.into(), 1.0), ("X".into(), -2.0)]),
            "substituting {known}"
        );
    }
}

#[test]
fn eliminate_1() {
    // X     - DNNBJ = (-84, -101)
    let mut row = Equ::new("X", Instr::From("DNNBJ".into(), (-84.0, -101.0)));
    // DNNBJ - HPNC  = (461,  -75)
    let pivot = Equ::new("DNNBJ", Instr::From("HPNC".into(), (461.0, -75.0)));

    row.eliminate("DNNBJ", &pivot);

    // X     - HPNC  = (377, -176)
    assert_eq!(
        row,
        Equ::new("X", Instr::From("HPNC".into(), (377.0, -176.0)))
    );
}

#[test]
fn eliminate_2() {
    // row:       X - A     = (3, 4)
    let mut row = Equ::new("X", Instr::From("A".into(), (3.0, 4.0)));
    // pivot:    -2X + A + B = (0, 0)
    let pivot = Equ::new("X", Instr::Between("A".into(), "B".into()));

    row.eliminate("A", &pivot);
    // expected:  -X + B     = (3, 4)
    //                 B     = (3, 4) + X
    assert_eq!(row, Equ::new("B", Instr::From("X".into(), (3.0, 4.0))));
}

#[test]
fn eliminate_3() {
    let mut row = Equ::new("X", Instr::From("A".into(), (3.0, 4.0)));
    let pivot = row.clone();

    row.eliminate("X", &pivot);

    assert!(row.elems.is_empty(), "row: {row:?}");
    assert_eq!(row.rhs, (0.0, 0.0));
}
