use std::collections::HashMap;

fn solution(input: &str) -> Result<u32, String> {
    let mut hash = HashMap::new();

    for line in input.lines() {
        let num = line.parse::<u32>().map_err(|e| e.to_string())?;

        *hash.entry(num).or_insert(0) += 1;
    }

    let mut v = hash.iter().collect::<Vec<_>>();
    v.sort_by(|a, b| b.1.cmp(a.1));

    v.iter().take(3).try_fold(1u32, |acc, &(number, _)| {
        acc.checked_mul(*number).ok_or_else(|| "Unable".to_string())
    })
}

fn main() {
    let input = include_str!("input.txt");
    let res = solution(input);
    println!("{res:?}");
}
