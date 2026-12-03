use std::collections::HashMap;

fn solution(input: &str) -> Result<u32, String> {
    let hash = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut moves = 0;
    let mut curr = 'r';

    for c in input.chars() {
        if let Some(curr_val) = hash.get(&curr) {
            if let Some(c_val) = hash.get(&c) {
                let distance = (6 + c_val - curr_val) % 6;

                moves += if distance == 0 { 6 } else { distance };
                curr = c;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests() {
        assert_eq!(solution("roygbv"), Ok(11));
        assert_eq!(solution("vbgyor"), Ok(30));
        assert_eq!(solution("vvvvvv"), Ok(35));
    }
}
