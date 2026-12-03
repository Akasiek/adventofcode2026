use adventofcode2026::utils;

fn main() -> anyhow::Result<()> {
    let input = utils::read_input(file!())?;

    utils::run_part("Part First", || part_one(&input).unwrap());
    utils::run_part("Part Two", || part_two(&input).unwrap());

    Ok(())
}
fn part_one(input: &str) -> anyhow::Result<i32> {
    let mut squares: i32 = 0;

    let mut trees: Vec<(i32, i32)> = Vec::new();
    for (x, row) in input.split_whitespace().enumerate() {
        for (y, char) in row.chars().enumerate() {
            if char == '.' {
                continue;
            }
            trees.push((x as i32, y as i32));
        }
    }

    for tree in trees.clone() {
        let trees_right: Vec<_> = trees
            .iter()
            .filter(|(x, y)| tree.0 == *x && tree.1 < *y)
            .map(|(_, y)| y - tree.1)
            .collect();

        let trees_down: Vec<_> = trees
            .iter()
            .filter(|(x, y)| tree.0 < *x && tree.1 == *y)
            .map(|(x, _)| x - tree.0)
            .collect();

        let mut possible_squares: Vec<i32> = Vec::new();
        for right in &trees_right {
            for down in &trees_down {
                if right == down {
                    possible_squares.push(*right);
                }
            }
        }

        for square in possible_squares {
            let found: Vec<_> = trees
                .iter()
                .filter(|(x, y)| square == (*x - tree.0) && square == (*y - tree.1))
                .collect();
            if !found.is_empty() {
                squares += 1;
            }
        }
    }

    Ok(squares)
}

fn part_two(input: &str) -> anyhow::Result<i32> {
    let mut squares: i32 = 0;

    let mut trees: Vec<(i32, i32)> = Vec::new();
    for (x, row) in input.split_whitespace().enumerate() {
        for (y, char) in row.chars().enumerate() {
            if char == '.' {
                continue;
            }
            trees.push((x as i32, y as i32));
        }
    }

    let occupied: std::collections::HashSet<_> = trees.iter().copied().collect();

    for (index, &start) in trees.iter().enumerate() {
        for &side in &trees[index + 1..] {
            let row_delta = side.0 - start.0;
            let col_delta = side.1 - start.1;

            let adjacent = (start.0 - col_delta, start.1 + row_delta);
            let opposite = (side.0 - col_delta, side.1 + row_delta);

            if adjacent > start
                && opposite > start
                && occupied.contains(&adjacent)
                && occupied.contains(&opposite)
            {
                squares += 1;
            }
        }
    }

    // for tree in trees.clone() {
    //     let possible_trees: Vec<_> = trees
    //         .iter()
    //         .filter(|(x, y)| (*x, *y) > tree)
    //         .map(|(x, y)| (x - tree.0, y - tree.1))
    //         .collect();
    //
    //     if possible_trees.iter().count() < 3 {
    //         continue;
    //     }
    //
    //     let possible_angles: Vec<(i32, i32)> = Vec::new();
    //
    //     for pos_tree in possible_trees.clone() {
    //         let another_x = -pos_tree.1;
    //         let another_y = pos_tree.0;
    //         let anothers: Vec<_> = possible_trees
    //             .iter()
    //             .filter(|(x, y)| another_x == *x && another_y == *y)
    //             .collect();
    //         let another = anothers.first();
    //         let another = match another {
    //             Some(another) => another,
    //             None => continue,
    //         };
    //
    //         let last_x = another.0 + pos_tree.0;
    //         let last_y = another.1 + pos_tree.1;
    //
    //         let lasts: Vec<_> = possible_trees
    //             .iter()
    //             .filter(|(x, y)| last_x == *x && last_y == *y)
    //             .collect();
    //         let last = lasts.first();
    //         match last {
    //             Some(_) => squares += 1,
    //             None => continue,
    //         };
    //     }
    // }

    Ok(squares)
}

#[test]
fn test_part() {
    let cases = [
        (
            r#"
#...#
.....
.....
.....
#...#
            "#,
            1,
        ),
        (
            r#"
.#..#
.....
.....
.#..#
.....
            "#,
            1,
        ),
        (
            r#"
.....
.....
.##..
.##..
.....
            "#,
            1,
        ),
        (
            r#"
#..#
.##.
.##.
#..#
            "#,
            2,
        ),
        (
            r#"
#.#.#
.....
#.#.#
.....
#.#.#
            "#,
            5,
        ),
        (
            r#"
#####
#####
#####
#####
#####
            "#,
            30,
        ),
    ];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn test_part_two() {
    let cases = [
        (
            r#"
.#...
....#
.....
#....
...#.
            "#,
            1,
        ),
        (
            r#"
..#..
.....
#...#
.....
..#..
            "#,
            1,
        ),
        (
            r#"
....#..
.......
#......
.......
......#
.......
..#....
            "#,
            1,
        ),
        (
            r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
            "#,
            6,
        ),
        (
            r#"
#.###
.##.#
##.##
.#.#.
.##.#
            "#,
            5,
        ),
        (
            r#"
#######
#######
#######
#######
#######
#######
#######
            "#,
            196,
        ),
    ];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
