use std::collections::HashMap;

fn solution(input: &str) -> Result<u32, String> {
    let hash = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut count_hash = HashMap::new();

    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .for_each(|c| *count_hash.entry(c).or_insert(0) += 1);

    let order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let ordered = order
        .into_iter()
        .flat_map(|c| {
            let count = count_hash.get(&c).unwrap_or(&0);
            std::iter::repeat_n(c, *count)
        })
        .collect::<String>();

    let mut moves = 0;
    let mut curr = 'r';

    for c in ordered.chars() {
        if let Some(curr_val) = hash.get(&curr) {
            if let Some(c_val) = hash.get(&c) {
                if curr_val == c_val {
                    moves += 6;
                } else if curr_val < c_val {
                    moves += c_val - curr_val;
                    curr = c;
                } else {
                    moves += 6 - curr_val + c_val;
                    curr = c;
                }
            }
        }
    }

    Ok(moves)
}

fn main() {
    let input = include_str!("input.txt");
    let res = solution(input);
    println!("{res:?}");
}
