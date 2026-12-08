adventofcode2026::day_main!(part_one, part_two);

fn part_one(input: &str) -> anyhow::Result<String> {
    let (seed, start, pass_len) = parse_input(input)?;
    Ok(gen_pass_two(seed, start, pass_len))
}

fn part_two(input: &str) -> anyhow::Result<String> {
    let (seed, start, pass_len) = parse_input(input)?;
    let start = start + 100_000_000_000_000;

    Ok(gen_pass_two(seed, start, pass_len))
}

fn parse_input(input: &str) -> anyhow::Result<(String, usize, usize)> {
    let lines = input
        .lines()
        .map(|s| s.split(": ").last().unwrap().to_string())
        .collect::<Vec<String>>();
    let seed = lines.get(0).unwrap().clone();
    let start = lines.get(1).unwrap().parse::<usize>()? - 1;
    let pass_len = lines.get(2).unwrap().parse::<usize>()?;
    Ok((seed, start, pass_len))
}

fn gen_pass_two(input: String, start: usize, pass_len: usize) -> String {
    let mut res: String = String::new();
    for p in start..(pass_len + start ) {
        res.push(char_at(input.as_bytes(), p) as char);
    }
    res
}

fn char_at(input: &[u8], p: usize) -> u8 {
    if p < input.len() {
        return input[p];
    }

    let mut n = ((2 * (p - input.len())) as f64).sqrt() as usize;
    while input.len() + n * (n + 1) / 2 > p {
        n -= 1;
    }
    while input.len() + (n + 1) * (n + 2) / 2 <= p {
        n += 1;
    }

    let chunk_start = input.len() + n * (n + 1) / 2;
    let j = p - chunk_start;

    char_at(input, 2 * n - j)
}

#[test]
fn test_part_one() {
    let cases = [(
        r#"Seed: abcde
Password start: 60
Password length: 8"#,
        "dceacbed",
    )];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn test_part_two() {
    let cases = [(
        r#"Seed: abcde
Password start: 60
Password length: 8"#,
        "edebcaac",
    )];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
