use adventofcode2026::utils;
use anyhow::Result;

const ROAD: &str = "roygbv";

fn main() -> Result<()> {
    let input = utils::read_input(file!())?;

    utils::run_part("Part First", || part_one(&input).unwrap());
    utils::run_part("Part Two", || part_two(&input).unwrap());

    Ok(())
}

fn part_one(input: &str) -> Result<i32> {
    let road: Vec<char> = ROAD.chars().collect();
    let mut distance: i32 = 0;

    for waypoint in input.chars() {
        let waypoint_pos = road.iter().position(|&color| color == waypoint).unwrap() as i32;
        let mut jump: i32 = waypoint_pos - distance % 6;
        if jump <= 0 {
            jump += 6
        }
        distance += jump;
    }

    Ok(distance)
}

fn part_two(input: &str) -> Result<i32> {
    let mut road: Vec<char> = ROAD.chars().collect();
    road.reverse();

    let mut new_input: String = String::new();
    let first_char = input.chars().collect::<Vec<char>>()[0];

    let mut char_counts: Vec<(char, i32)> = road.clone().iter().map(|c| (*c, 0)).collect();

    for waypoint in input.chars() {
        let waypoint_pos = char_counts
            .iter()
            .position(|&color| color.0 == waypoint)
            .unwrap();

        char_counts[waypoint_pos].1 += 1;
    }

    let has_red = char_counts
        .iter()
        .any(|&(ch, count)| ch == 'r' && count > 0);

    let leading_char = if has_red { 'r' } else { first_char };
    let first_char_pos = char_counts
        .iter()
        .position(|&(ch, _)| ch == leading_char)
        .unwrap();
    char_counts[..=first_char_pos].rotate_right(1);

    for char_count in char_counts {
        for _ in 0..char_count.1 {
            new_input.push(char_count.0);
        }
    }

    Ok(part_one(new_input.as_str())?)
}

#[test]
fn part_one_matches_expected_distances() {
    let cases = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn part_two_matches_expected_distances() {
    let cases = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
