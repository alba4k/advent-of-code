fn part1(grid: &[&[u8]]) -> i32 {
    let mut squares: i32 = 0;

    let n = grid.len();
    let m = grid[0].len();
    let tree_at = |i: usize, j: usize| grid[i][j] == b'#';

    for i in 0..n {
        for j in 0..m {
            if tree_at(i, j) {
                let mut square_size = 1;
                while i + square_size < n && j + square_size < m {
                    if tree_at(i + square_size, j + square_size)
                        && tree_at(i, j + square_size)
                        && tree_at(i + square_size, j)
                    {
                        squares += 1;
                    }
                    square_size += 1;
                }
            }
        }
    }

    squares
}

fn part2(grid: &[&[u8]]) -> i32 {
    let mut squares: i32 = 0;

    let n = grid.len();
    let m = grid[0].len();
    let tree_at = |i: usize, j: usize| grid[i][j] == b'#';

    for i in 0..n {
        for j in 0..m {
            if tree_at(i, j) {
                let mut square_size = 1;

                while i + square_size < n {
                    for rotation in 0..square_size {
                        if j + square_size - rotation >= m {
                            continue;
                        }
                        if j.checked_sub(rotation).is_none() {
                            break;
                        }

                        if tree_at(i + rotation, j + square_size - rotation)
                            && tree_at(i + square_size - rotation, j - rotation)
                            && tree_at(i + square_size, j + square_size - rotation)
                        {
                            squares += 1;
                        }
                    }

                    square_size += 1;
                }
            }
        }
    }

    squares
}

fn main() {
    let text: String = std::fs::read_to_string("input").expect("failed to read input");
    let input: Vec<&[u8]> = text.lines().map(str::as_bytes).collect();

    println!("p1: {}", part1(&input));
    println!("p2: {}", part2(&input));
}
