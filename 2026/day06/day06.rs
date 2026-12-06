use std::collections::VecDeque;

fn part1(adj: &[Vec<usize>]) -> usize {
    let n = adj.len();
    let mut d = vec![vec![i32::MAX; n]; n];

    for (u, du) in d.iter_mut().enumerate() {
        let mut queue = VecDeque::from([u]);
        du[u] = 0;
        while let Some(v) = queue.pop_front() {
            for &w in &adj[v] {
                if du[w] == i32::MAX {
                    du[w] = du[v] + 1;
                    queue.push_back(w);
                }
            }
        }
    }

    d.iter()
        .enumerate()
        .map(|(i, dists)| {
            (
                i,
                *(dists.iter().filter(|d| **d != i32::MAX).max().unwrap()),
            )
        })
        .filter(|(_, maxdist)| *maxdist != 0)
        .min_by(|(_, a), (_, b)| a.cmp(b))
        .unwrap()
        .0
}

fn part2(adj: &[Vec<usize>]) -> (isize, isize) {
    type Sym = fn(isize, isize) -> (isize, isize);

    let grid_size = adj.iter().filter(|l| !l.is_empty()).count().isqrt();

    let mut added = vec![false; adj.len()];

    let corner = adj.iter().position(|l| l.len() == 2).unwrap();
    added[corner] = true;
    let mut first_row = vec![corner];

    for _ in 1..grid_size {
        let prev = *first_row.last().unwrap();
        let next = adj[prev]
            .iter()
            .copied()
            .filter(|&u| !added[u])
            .min_by_key(|&u| adj[u].iter().filter(|&&v| !added[v]).count())
            .unwrap();
        added[next] = true;
        first_row.push(next);
    }

    let mut grid = vec![first_row];

    for _ in 1..grid_size {
        let row = grid
            .last()
            .unwrap()
            .iter()
            .map(|&up| {
                let next = adj[up].iter().copied().find(|&u| !added[u]).unwrap();
                added[next] = true;
                next
            })
            .collect();
        grid.push(row);
    }

    let pos = |id: usize| {
        grid.iter()
            .enumerate()
            .find_map(|(i, row)| {
                row.iter()
                    .position(|&c| c == id)
                    .map(|j| (i.cast_signed(), j.cast_signed()))
            })
            .unwrap()
    };
    let found = [1, 2, 3].map(pos);
    let target = pos(2026);

    let syms: [Sym; 8] = [
        |i, j| (i, j),
        |i, j| (-i, j),
        |i, j| (i, -j),
        |i, j| (-i, -j),
        |i, j| (j, i),
        |i, j| (-j, i),
        |i, j| (j, -i),
        |i, j| (-j, -i),
    ];

    let known = [(47, 30), (29, 59), (56, 35)];

    let (sym, (tx, ty)) = syms
        .iter()
        .find_map(|s| {
            let p = found.map(|(i, j)| s(i, j));
            let t = (known[0].0 - p[0].0, known[0].1 - p[0].1);
            p.iter()
                .zip(&known)
                .all(|(p, k)| (k.0 - p.0, k.1 - p.1) == t)
                .then_some((s, t))
        })
        .unwrap();

    let (x, y) = sym(target.0, target.1);
    (x + tx, y + ty)
}

fn main() {
    let text = std::fs::read_to_string("input").expect("failed to read input");
    let mut adj = vec![Vec::new(); 2027];

    for line in text.lines() {
        let (u, list) = line.split_once('-').unwrap();
        let u: usize = u.parse().unwrap();
        for v in list.split(',') {
            let v: usize = v.parse().unwrap();
            adj[u].push(v);
            adj[v].push(u);
        }
    }

    println!("p1: {}", part1(&adj));
    let p2 = part2(&adj);
    println!("p2: {},{}", p2.0, p2.1);
}
