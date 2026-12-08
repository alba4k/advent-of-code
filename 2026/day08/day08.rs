fn part1(seed: &str, start: usize, len: usize) -> String {
    let mut pw = String::new();
    pw.push_str(seed);

    let mut iter = 0;

    while pw.len() < start + len {
        let to_append: String = pw[iter..=2 * iter].chars().rev().collect();
        pw.push_str(&to_append);
        iter += 1;
    }

    (&pw[start - 1..start + len - 1]).to_string()
}

fn position(seed: &str, pos: usize) -> char {
    let mut len = seed.len();
    let mut iteration = 1; // first iter where pos exists
    let mut nth = 0;

    if pos <= len {
        return seed.as_bytes()[pos - 1] as char;
    }

    while pos > len {
        nth = pos - len;
        len += iteration;
        iteration += 1;
    }
    iteration -= 1;

    position(seed, iteration + iteration - nth)
}

fn part2(seed: &str, start: usize, len: usize) -> String {
    let x = start + 1e14 as usize;
    (x..x + len).map(|i| position(seed, i)).collect()
}

fn main() {
    let text = std::fs::read_to_string("input").expect("failed to read input");
    let [seed, start, len] = text
        .lines()
        .map(|l| l.split_once(": ").unwrap().1)
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected 3 lines");
    };
    let (start, len): (usize, usize) = (start.parse().unwrap(), len.parse().unwrap());

    println!("p1: {}", part1(seed, start, len));
    println!("p2: {}", part2(seed, start, len));
}
