fn part1(codes: &[&[u8]]) -> usize {
    let maxlen = codes.iter().map(|code| code.len()).max().unwrap_or(0);

    codes
        .iter()
        .map(|code| {
            for len in 1..=maxlen {
                let mut known: Vec<u8> = vec![0; len];

                let mut works: bool = true;
                for i in 0..code.len() {
                    if code[i] != b'?' {
                        if known[i % len] != 0 && known[i % len] != code[i] {
                            works = false;
                            break;
                        }

                        known[i % len] = code[i];
                    }
                }

                if works {
                    return len;
                }
            }

            code.len()
        })
        .sum()
}

fn part2(codes: &[&[u8]]) -> usize {
    let joined = codes.concat();
    part1(&[&joined])
}

fn main() {
    let text: String = std::fs::read_to_string("input").expect("failed to read input");
    let input: Vec<&[u8]> = text.lines().map(str::as_bytes).collect();

    println!("p1: {}", part1(&input));
    println!("p2: {}", part2(&input));
}
