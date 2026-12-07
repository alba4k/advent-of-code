use std::collections::HashMap;

fn part1(lines: &[&str]) -> (i32, i32) {
    let mut known: HashMap<&str, (i32, i32)> = HashMap::new();

    let parse_pair = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };

    loop {
        for line in lines {
            let (name, rest) = line.split_once(" is ").unwrap();

            if let Some(c) = rest.strip_prefix("at ") {
                known.insert(name, parse_pair(c));
            } else if let Some(r) = rest.strip_prefix("between ") {
                let (a, b) = r.split_once(" and ").unwrap();
                match (known.get(name), known.get(a), known.get(b)) {
                    (None, Some(pa), Some(pb)) => {
                        known.insert(name, (i32::midpoint(pa.0, pb.0), i32::midpoint(pa.1, pb.1)));
                    }
                    (Some(pn), None, Some(pb)) => {
                        known.insert(a, (2 * pn.0 - pb.0, 2 * pn.1 - pb.1));
                    }
                    (Some(pn), Some(pa), None) => {
                        known.insert(b, (2 * pn.0 - pa.0, 2 * pn.1 - pa.1));
                    }
                    _ => {}
                }
            } else {
                let (d, from) = rest.split_once(" from ").unwrap();
                let d = parse_pair(d);
                match (known.get(name), known.get(from)) {
                    (None, Some(p)) => {
                        known.insert(name, (p.0 + d.0, p.1 + d.1));
                    }
                    (Some(p), None) => {
                        known.insert(from, (p.0 - d.0, p.1 - d.1));
                    }
                    _ => {}
                }
            }
        }

        if let Some(&p) = known.get("SHOVEL") {
            return p;
        }
    }
}

fn part2(lines: &[&str]) -> (i32, i32) {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };
    let parse_pair = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap())
    };

    let mut equations: Vec<(Vec<(usize, f64)>, (f64, f64))> = Vec::new();

    for line in lines {
        let (name, rest) = line.split_once(" is ").unwrap();
        let n = id(name);

        equations.push(if let Some(c) = rest.strip_prefix("at ") {
            (vec![(n, 1.0)], parse_pair(c))
        } else if let Some(r) = rest.strip_prefix("between ") {
            let (a, b) = r.split_once(" and ").unwrap();
            (vec![(n, 2.0), (id(a), -1.0), (id(b), -1.0)], (0.0, 0.0))
        } else {
            let (d, from) = rest.split_once(" from ").unwrap();
            (vec![(n, 1.0), (id(from), -1.0)], parse_pair(d))
        });
    }

    let cols = ids.len();
    let mut m = vec![vec![0.0; cols + 2]; equations.len()];
    for (row, (terms, (bx, by))) in equations.iter().enumerate() {
        for &(col, coeff) in terms {
            m[row][col] += coeff;
        }
        m[row][cols] = *bx;
        m[row][cols + 1] = *by;
    }

    let mut pivot_col = Vec::new();
    let mut r = 0;
    for c in 0..cols {
        let Some(p) = (r..m.len())
            .filter(|&i| m[i][c].abs() > 1e-12)
            .max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))
        else {
            continue;
        };
        m.swap(r, p);

        let pivot = m[r][c];
        m[r].iter_mut().for_each(|v| *v /= pivot);
        let pivot_row = m[r].clone();

        for (i, row) in m.iter_mut().enumerate() {
            let factor = row[c];
            if i != r && factor.abs() > 1e-12 {
                row.iter_mut()
                    .zip(&pivot_row)
                    .for_each(|(v, p)| *v -= factor * p);
            }
        }

        pivot_col.push(c);
        r += 1;
    }

    let row = &m[pivot_col.iter().position(|&c| c == ids["X"]).unwrap()];
    (row[cols].round() as i32, row[cols + 1].round() as i32)
}

fn main() {
    let text = std::fs::read_to_string("input").expect("failed to read input");
    let mut input: Vec<&str> = Vec::new();
    for line in text.lines() {
        input.push(line);
    }

    let (x, y) = part1(&input);
    println!("p1: {x},{y}");
    let (x, y) = part2(&input);
    println!("p2: {x},{y}");
}
