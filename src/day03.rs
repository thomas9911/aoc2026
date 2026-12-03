use std::collections::BTreeSet;

pub fn parse(input: &str) -> (BTreeSet<(usize, usize)>, usize, usize) {
    let mut grid = BTreeSet::new();

    let input = input.trim();

    let mut x_max = 0;
    let mut y_max = 0;
    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                grid.insert((x, y));
            }
            x_max = x;
        }
        y_max = y;
    }

    (grid, x_max, y_max)
}

pub fn day03a(input: &str) -> usize {
    let (grid, x_max, y_max) = parse(input);

    // for each point find the diagonals
    // for each diagonal find if the corners are there
    // if have corners => square, else not
    let mut squares = 0;
    for x in 0..=x_max {
        for y in 0..=y_max {
            if grid.contains(&(x, y)) {
                let xd = x_max - x;
                let yd = y_max - y;
                for d in 1..=xd.min(yd) {
                    if grid.contains(&(x + d, y + d)) {
                        if grid.contains(&(x + d, y)) && grid.contains(&(x, y + d)) {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

pub fn day03b(input: &str) -> usize {
    let (grid, x_max, y_max) = parse(input);

    let mut squares = 0;
    for x in 0..=x_max {
        for y in 0..=y_max {
            let xd = x_max - x;
            let yd = y_max - y;
            for d in 1..=xd.min(yd) {
                let new_y = y + d;
                let new_x = x + d;
                for rot_i in 0..d {
                    let top_left_x = x + rot_i;
                    let top_right_y = y + rot_i;
                    let bottom_right_x = new_x.checked_sub(rot_i);
                    let bottom_left_y = new_y.checked_sub(rot_i);
                    if let Some(bottom_right_x) = bottom_right_x
                        && let Some(bottom_left_y) = bottom_left_y
                    {
                        if grid.contains(&(top_left_x, y))
                            && grid.contains(&(bottom_right_x, new_y))
                            && grid.contains(&(new_x, top_right_y))
                            && grid.contains(&(x, bottom_left_y))
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

#[test]
fn day03a_test() {
    assert_eq!(
        2,
        day03a(
            "
#..#
.##.
.##.
#..#"
        )
    );
    assert_eq!(
        2,
        day03a(
            "
#...#
.....
..#.#
.....
#.#.#"
        )
    );

    let data = std::fs::read_to_string("./data/day03.txt").unwrap();
    assert_eq!(334, day03a(&data));
}

#[test]
fn day03b_test() {
    assert_eq!(
        1,
        day03b(
            "
.#...
....#
.....
#....
...#.
"
        )
    );

    assert_eq!(
        6,
        day03b(
            "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
        )
    );

    assert_eq!(
        5,
        day03b(
            "
#.###
.##.#
##.##
.#.#.
.##.#
"
        )
    );

    assert_eq!(
        196,
        day03b(
            "
#######
#######
#######
#######
#######
#######
#######
"
        )
    );

    let data = std::fs::read_to_string("./data/day03.txt").unwrap();
    assert_eq!(1620, day03b(&data));
}
