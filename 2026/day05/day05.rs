use std::collections::HashSet;

fn apply(what: &str, num: &str) -> String {
    let parse = |s: &str| s.parse::<i32>().unwrap();

    let obtained = match what.as_bytes()[0] {
        b'*' => (parse(num) * parse(&what[1..])).to_string(),
        b'/' => (parse(num) / parse(&what[1..])).to_string(),
        // oct
        b'o' => format!("{:o}", parse(num)),
        // bksp
        b'b' => {
            let s = &num[0..num.len() - 1];
            if s.is_empty() {
                "0".to_string()
            } else {
                s.to_string()
            }
        }
        _ => match what.split_once("->") {
            Some((before, after)) => num.replace(before, after),
            None => format!("{}{what}", if num == "0" { "" } else { num }),
        },
    };

    if obtained.len() > 4 {
        num.to_string()
    } else {
        obtained
    }
}

fn part1(buttons: &[&str]) -> i32 {
    let mut reachable: HashSet<String> = HashSet::from(["0".to_string()]);
    let mut frontier: Vec<String> = vec!["0".to_string()];

    for _ in 0..3 {
        let mut next = Vec::new();
        for num in &frontier {
            for but in buttons {
                let res = apply(but, num);
                if reachable.insert(res.clone()) {
                    next.push(res);
                }
            }
        }
        frontier = next;
    }

    reachable.iter().map(|n| (*n).parse::<i32>().unwrap()).sum()
}

fn part2(buttons: &[&str]) -> i32 {
    let mut reachable: HashSet<String> = HashSet::from(["0".to_string()]);
    let mut frontier: Vec<String> = vec!["0".to_string()];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for num in &frontier {
            for but in buttons {
                let res = apply(but, num);
                if reachable.insert(res.clone()) {
                    next.push(res);
                }
            }
        }
        frontier = next;
    }

    reachable.iter().map(|n| (*n).parse::<i32>().unwrap()).sum()
}

fn main() {
    let text: String = std::fs::read_to_string("input").unwrap_or_default();
    let input: Vec<&str> = text.trim().split(' ').map(|b| &b[1..b.len() - 1]).collect();

    println!("p1: {}", part1(&input));
    println!("p2: {}", part2(&input));
}
