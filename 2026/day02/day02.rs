use std::cmp::Ordering;

fn part1(program: &str, pattern: &str) -> usize {
    let mut last: char = 'r';
    let mut distance: usize = 0;

    for next in program.chars() {
        let i: usize = pattern.find(last).unwrap();
        let j: usize = pattern.find(next).unwrap();

        distance += match i.cmp(&j) {
            Ordering::Equal => 6,
            Ordering::Less => j - i,
            Ordering::Greater => 6 - i + j,
        };

        last = next;
    }

    distance
}

fn part2(program: &str, pattern: &str) -> i32 {
    let mut counts: [i32; 6] = [0; 6];
    let mut distance: i32 = 0;

    for c in program.chars() {
        let i: usize = pattern.find(c).unwrap();
        counts[i] += 1;
    }

    let mut switch_cost: i32 = 0;
    for i in [0, 5, 4, 3, 2, 1] {
        while counts[i] > 0 {
            distance += 6 - switch_cost;
            switch_cost = 0;
            counts[i] -= 1;
        }
        switch_cost += 1;
    }

    distance
}

fn main() {
    let input: String = std::fs::read_to_string("input")
        .expect("failed to read input")
        .trim()
        .to_string();

    println!("p1: {}", part1(&input, "roygbv"));
    println!("p2: {}", part2(&input, "roygbv"));
}
