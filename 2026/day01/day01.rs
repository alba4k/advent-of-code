fn part1(nums: &Vec<usize>) -> usize {
    let mut freqs: [i32; 1000] = [0; 1000];

    for n in nums {
        freqs[*n] += 1;
    }

    let mut res: [usize; 3] = [0; 3];

    for max in &mut res {
        let max_i = freqs
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.cmp(b))
            .map(|(index, _)| index)
            .unwrap();
        *max = max_i;
        freqs[max_i] = 0;
    }

    res.iter().product()
}

fn part2(nums: &Vec<usize>) -> usize {
    let mut freqs: [i32; 1000] = [0; 1000];

    for n in nums {
        freqs[*n] += 1;
    }

    let mut res: [usize; 3] = [0; 3];

    for min in &mut res {
        let min_i = freqs
            .iter()
            .enumerate()
            .filter(|&(_, &freq)| freq > 0)
            .min_by(|(_, a), (_, b)| a.cmp(b))
            .map(|(index, _)| index)
            .unwrap();

        *min = min_i;
        freqs[min_i] = 0;
    }

    res.iter().product()
}

fn main() {
    let input: Vec<usize> = std::fs::read_to_string("input")
        .expect("failed to read input")
        .lines()
        .map(|s| s.trim().parse::<usize>().unwrap())
        .collect();

    println!("p1: {}", part1(&input));
    println!("p2: {}", part2(&input));
}
