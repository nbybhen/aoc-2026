use std::collections::HashMap;

fn solution(input: &str) -> Result<u32, String> {
    let hash = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut order = [
        ('r', 0u32),
        ('v', 0),
        ('b', 0),
        ('g', 0),
        ('y', 0),
        ('o', 0),
    ];

    for c in input.chars().filter(|c| !c.is_whitespace()) {
        match c {
            'r' => order[0].1 += 1,
            'v' => order[1].1 += 1,
            'b' => order[2].1 += 1,
            'g' => order[3].1 += 1,
            'y' => order[4].1 += 1,
            'o' => order[5].1 += 1,
            _ => unreachable!(),
        }
    }

    let mut curr = 'r';
    let mut moves = 0;

    for (k, v) in order.iter().filter(|(_, c)| *c > 0) {
        let distance = (6 + hash.get(&k).unwrap_or(&0) - hash.get(&curr).unwrap_or(&0)) % 6;

        moves += if distance == 0 { 6 } else { distance };
        curr = *k;

        moves += v.saturating_sub(1) * 6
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
        assert_eq!(solution("rybryb"), Ok(32));
        assert_eq!(solution("groovyyoyo"), Ok(55));
        assert_eq!(solution("roygbvroygbvroygbv"), Ok(103));
    }
}
