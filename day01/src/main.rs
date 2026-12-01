use std::io::stdin;

fn main() {
    let mut freq = [0; 1000];
    let nums = stdin()
        .lines()
        .map(|s| s.unwrap().parse::<usize>().unwrap());
    for n in nums {
        freq[n] += 1;
    }
    let mut freq: Vec<(usize, usize)> = freq.into_iter().enumerate().collect();
    freq.sort_unstable_by_key(|(_id, count)| *count);

    println!(
        "{}",
        freq[997..1000]
            .into_iter()
            .map(|(id, _)| *id)
            .product::<usize>()
    );

    let start = freq.partition_point(|(_, c)| *c == 0);
    println!(
        "{}",
        freq[start..start + 3]
            .into_iter()
            .map(|(id, _)| *id)
            .product::<usize>()
    );
}
