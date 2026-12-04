use crate::Case;

pub const TESTS: &[Case] = cases![t_part_1, t_part_2];
pub const BENCHES: &[Case] = cases![b_part_1, b_part_2];

#[derive(Copy, Clone, Eq, PartialEq)]
enum Square {
    Empty,
    Obstacle,
    Up,
    Down,
    Left,
    Right,
}

fn parse(input: &str) -> (Vec<Square>, usize, usize) {
    use Square::*;
    let (grid, rows, cols) = {
        input.trim().lines().fold(
            (Vec::with_capacity(input.len()), 0usize, None),
            |(mut grid, rows, cols), line| {
                let line = line.trim();
                grid.extend(line.chars().map(|c| match c {
                    '#' => Obstacle,
                    '^' => Up,
                    '>' => Right,
                    'v' => Down,
                    '<' => Left,
                    _ => Empty,
                }));
                (
                    grid,
                    rows + 1,
                    match cols {
                        Some(prev) => {
                            let curr = line.len();
                            assert_eq!(prev, curr);
                            Some(curr)
                        }
                        None => Some(line.len()),
                    },
                )
            },
        )
    };
    let cols = cols.expect("Cannot count columns in the map grid");
    (grid, rows, cols)
}

fn part_1(input: &str) -> usize {
    use Square::*;
    let (mut grid, rows, cols) = parse(input);
    assert_eq!(rows * cols, grid.len());
    let mut visited = vec![false; grid.len()];
    let mut pos = grid
        .iter()
        .position(|s| match s {
            Empty | Obstacle => false,
            Up | Down | Left | Right => true,
        })
        .expect("Cannot find the initial position");
    loop {
        visited[pos] = true;
        let (x, y) = (pos % cols, pos / cols);
        if x == 0 || y == 0 || x + 1 == cols || y + 1 == rows {
            // Reached the boundary.
            break visited.iter().filter(|&&v| v).count();
        }
        let dir = std::mem::replace(&mut grid[pos], Empty);
        let next = match dir {
            Empty | Obstacle => panic!("Unexpected"),
            Up => pos - cols,
            Down => pos + cols,
            Left => pos - 1,
            Right => pos + 1,
        };
        match grid[next] {
            Empty => {
                grid[next] = dir;
                pos = next;
            }
            Obstacle => {
                grid[pos] = match dir {
                    Empty | Obstacle => panic!("Unexpected"),
                    Up => Right,
                    Down => Left,
                    Left => Up,
                    Right => Down,
                }
            }
            Up | Down | Left | Right => panic!("Unexpected"),
        }
    }
}

fn propagate_backwards(
    grid: &[Square],
    maybe_obstacle: &mut [bool],
    rows: usize,
    cols: usize,
    mut pos: usize,
) {
    use Square::*;
    let dir = grid[pos];
    loop {
        let (x, y) = (pos % cols, pos / cols);
        if x == 0 || y == 0 || x + 1 == cols || y + 1 == rows || matches!(grid[pos], Obstacle) {
            // Reached the boundary.
            break;
        }
        let (obpos, next) = match dir {
            Empty | Obstacle => panic!("Unexpected"),
            Up => (pos - 1, pos + cols),
            Down => (pos + 1, pos - cols),
            Left => (pos + cols, pos + 1),
            Right => (pos - cols, pos - 1),
        };
        maybe_obstacle[obpos] = match grid[obpos] {
            Empty => true,
            _ => false,
        };
        pos = next;
    }
}

fn part_2(input: &str) -> usize {
    use Square::*;
    let (mut grid, rows, cols) = parse(input);
    assert_eq!(rows * cols, grid.len());
    let mut maybe_obstacles = vec![false; grid.len()];
    let mut obstacles = vec![false; grid.len()];
    let mut pos = grid
        .iter()
        .position(|s| match s {
            Empty | Obstacle => false,
            Up | Down | Left | Right => true,
        })
        .expect("Cannot find the initial position");
    propagate_backwards(&grid, &mut maybe_obstacles, rows, cols, pos);
    loop {
        let (x, y) = (pos % cols, pos / cols);
        if x == 0 || y == 0 || x + 1 == cols || y + 1 == rows {
            // Reached the boundary.
            break;
        }
        let dir = std::mem::replace(&mut grid[pos], Empty);
        let next = match dir {
            Empty | Obstacle => panic!("Unexpected"),
            Up => pos - cols,
            Down => pos + cols,
            Left => pos - 1,
            Right => pos + 1,
        };
        match grid[next] {
            Empty => {
                grid[next] = dir;
                pos = next;
                if maybe_obstacles[next] {
                    obstacles[next] = true;
                }
            }
            Obstacle => {
                grid[pos] = match dir {
                    Empty | Obstacle => panic!("Unexpected"),
                    Up => Right,
                    Down => Left,
                    Left => Up,
                    Right => Down,
                };
                propagate_backwards(&grid, &mut maybe_obstacles, rows, cols, pos);
            }
            Up | Down | Left | Right => panic!("Unexpected"),
        }
    }
    obstacles.iter().filter(|&&ob| ob).count()
}

fn t_part_1() {
    assert_eq!(part_1(EXAMPLE), 41);
    assert_eq!(part_1(INPUT), 4758);
}

fn t_part_2() {
    assert_eq!(part_2(EXAMPLE), 6);
    assert_eq!(part_2(INPUT), 298);
}

fn b_part_1() {
    std::hint::black_box(part_1(std::hint::black_box(INPUT)));
}

fn b_part_2() {
    std::hint::black_box(part_2(std::hint::black_box(INPUT)));
}

const EXAMPLE: &str = "
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...";

const INPUT: &str = include_str!("../../../inputs/2024/day_6.txt");
