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
            if grid.get(&(x, y)).is_some() {
                let xd = x_max - x;
                let yd = y_max - y;
                for d in 1..=xd.min(yd) {
                    if grid.get(&(x + d, y + d)).is_some() {
                        if grid.get(&(x + d, y)).is_some() && grid.get(&(x, y + d)).is_some() {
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

    // for each point find the all the opposites
    // for each opposite find if the corners are there
    // if have corners => square, else not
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
                        if grid.get(&(top_left_x, y)).is_some()
                            && grid.get(&(bottom_right_x, new_y)).is_some()
                            && grid.get(&(new_x, top_right_y)).is_some()
                            && grid.get(&(x, bottom_left_y)).is_some()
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
