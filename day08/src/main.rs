use std::io::stdin;

fn find_n(start: &[char], pos: usize) -> usize {
    if pos < start.len() {
        return 0;
    }
    let mut n = 0u64;
    let l = start.len() as u64;
    for i in 1.. {
        n += i;
        if (pos as u64) < (l + n) {
            return i as usize;
        }
    }
    unreachable!()
}

fn offset(s: &[char], n: usize, i: usize) -> usize {
    if i < s.len() {
        return i;
    }

    let sn1 = ((n - 1) * n) / 2;
    let j = i - s.len();
    j - sn1
}

fn find_pos(s: &[char], i: usize) -> usize {
    if i < s.len() {
        return i;
    }
    let n = find_n(s, i);

    let prev = 2 * (n - 1) - offset(s, n, i);

    find_pos(s, prev)
}

fn nth_char(s: &[char], n: usize) -> char {
    s[find_pos(s, n)]
}

fn find_pass(s: &[char], start: usize, len: usize) -> String {
    ((start - 1)..).take(len).map(|n| nth_char(s, n)).collect()
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let seed: String = lines[0].split_whitespace().last().unwrap().to_owned();
    let start: usize = lines[1].split_whitespace().last().unwrap().parse().unwrap();
    let len: usize = lines[2].split_whitespace().last().unwrap().parse().unwrap();

    let s: Vec<char> = seed.chars().collect();

    println!("{}", find_pass(&s, start, len));
    println!("{}", find_pass(&s, start + 100000000000000, len));
}

#[test]
fn test_find_s() {
    // abcde                = 0
    // ^
    // abcdea               = 1
    //  ^^  |
    // abcdeacb             = 3
    //   ^^^ ||
    // abcdeacbedc          = 6
    //    ^^^^ |||
    // abcdeacbedccaed      = 10
    //     ^^^^^  ||||
    // abcdeacbedccaedebcae = 15
    //      ^^^^^^    |||||

    let start: Vec<char> = "abcde".chars().collect();
    for pos in 0..5 {
        assert_eq!(0, find_n(&start, pos))
    }
    assert_eq!(1, find_n(&start, 5));
    for pos in 6..=7 {
        assert_eq!(2, find_n(&start, pos))
    }
    for pos in 8..=10 {
        assert_eq!(3, find_n(&start, pos))
    }
    for pos in 11..=14 {
        assert_eq!(4, find_n(&start, pos))
    }
}

#[test]
fn test_find_pos() {
    // abcdeacbedccaedebcae = 15 (5)
    //      ^^^^^^    |||||
    // 01234021432204341204
    let start: Vec<char> = "abcde".chars().collect();
    let answers = [0, 1, 2, 3, 4, 0, 2, 1, 4, 3, 2, 2, 0, 4, 3, 4, 1, 2, 0, 4];
    for (i, answer) in answers.into_iter().enumerate() {
        assert_eq!(answer, find_pos(&start, i));
    }
}

#[test]
fn test_offset() {
    // abcdeacbedccaedebcae = 15 (5)
    //      ^^^^^^    |||||

    // 01234001012012301234
    let start: Vec<char> = "abcde".chars().collect();
    let expected = [0, 1, 2, 3, 4, 0, 0, 1, 0, 1, 2, 0, 1, 2, 3, 0, 1, 2, 3, 4];
    for (i, e) in expected.into_iter().enumerate() {
        assert_eq!(e, offset(&start, find_n(&start, i), i));
    }
}

#[test]
fn test_nth_char() {
    let start: Vec<char> = "abcde".chars().collect();
    for i in 0..start.len() {
        assert_eq!(start[i], nth_char(&start, i));
    }
    let full: Vec<char> = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        .chars()
        .collect();

    for i in 0..full.len() {
        assert_eq!(full[i], nth_char(&start, i), "i: {i}");
    }

    for i in (60..).take(8) {
        assert_eq!(full[i], nth_char(&start, i), "i: {i}");
    }

    assert_eq!("dceacbed", find_pass(&start, 60, 8));
}
