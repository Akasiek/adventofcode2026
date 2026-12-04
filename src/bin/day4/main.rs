use adventofcode2026::utils;

fn main() -> anyhow::Result<()> {
    let input = utils::read_input(file!())?;

    utils::run_part("Part First", || part_one(&input).unwrap());
    utils::run_part("Part Two", || part_two(&input).unwrap());

    Ok(())
}

fn part_one(input: &str) -> anyhow::Result<i32> {
    let mut sum_smallest = 0;
    for line in input.split_whitespace() {
        let smallest = get_line_smallest(line);
        sum_smallest += smallest;
    }

    Ok(sum_smallest)
}

fn part_two(input: &str) -> anyhow::Result<i32> {
    let long_line: String = input.split_whitespace().collect();

    Ok(get_line_smallest(long_line.as_str()))
}

fn get_line_smallest(line: &str) -> i32 {
    let mut smallest: i32 = 0;
    let map: Vec<(i32, char)> = line
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .map(|(s, c)| (s as i32, c))
        .collect();

    for size in 1..=line.chars().count() {
        let mut not_repeated_pos: Vec<(i32, char)> = Vec::with_capacity(size);
        let mut repeats = false;

        for (char_pos, char) in map.clone() {
            let pos = char_pos % size as i32;

            if not_repeated_pos.iter().any(|&(p, c)| p == pos && c != char) {
                repeats = true;
                break;
            }
            not_repeated_pos.push((pos, char));
        }

        if !repeats {
            smallest = size as i32;
            break;
        }
    }

    smallest
}

#[test]
fn test_part() {
    let cases = [
        (
            r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
        "#,
            16,
        ),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("??????", 1),
        ("go", 0),
        ("????yy???", 1),
    ];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn test_part_two() {
    let cases = [(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16,
    )];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
