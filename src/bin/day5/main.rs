adventofcode2026::day_main!(part_one, part_two);

#[derive(Debug)]
struct Operations {
    digits: Vec<i32>,
    has_oct: bool,
    has_bksp: bool,
    multiply: Vec<i32>,
    divide: Vec<i32>,
    swap: Vec<(i32, i32)>,
}

impl Operations {
    fn default() -> Operations {
        Operations {
            digits: Vec::new(),
            has_oct: false,
            has_bksp: false,
            multiply: Vec::new(),
            divide: Vec::new(),
            swap: Vec::new(),
        }
    }

    fn next_values(&self, value: i32) -> anyhow::Result<Vec<i32>> {
        let mut next = Vec::new();

        for &digit in &self.digits {
            next.push(value * 10 + digit);
        }

        for &multiplier in &self.multiply {
            next.push(value * multiplier);
        }

        for &divisor in &self.divide {
            if let Some(result) = value.checked_div(divisor) {
                next.push(result);
            }
        }

        if self.has_bksp {
            next.push(value / 10);
        }

        if self.has_oct {
            next.push(format!("{value:o}").parse::<i32>()?);
        }

        let display = value.to_string();
        for &(from, to) in &self.swap {
            let replaced = display.replace(from.to_string().as_str(), &to.to_string());
            next.push(replaced.parse::<i32>()?);
        }

        Ok(next)
    }
}

fn part_one(input: &str) -> anyhow::Result<i32> {
    let operations = get_operations(input)?;
    let mut seen = std::collections::HashSet::from([0]);
    let mut current = vec![0];

    for _ in 0..3 {
        let mut next = Vec::new();

        for value in current {
            for result in operations.next_values(value)? {
                if seen.insert(result) {
                    next.push(result);
                }
            }
        }

        current = next;
    }

    Ok(seen.iter().sum())
}

fn part_two(input: &str) -> anyhow::Result<i32> {
    let operations = get_operations(input)?;
    let mut seen = std::collections::HashSet::from([0]);
    let mut current = vec![0];

    loop {
        let mut next = Vec::new();

        for value in current {
            for result in operations.next_values(value)? {
                if result.to_string().len() >= 5 {
                    continue;
                }

                if seen.insert(result) {
                    next.push(result);
                }
            }
        }

        if !next.iter().any(|n| n.to_string().len() < 5) {
            break;
        }

        current = next;
    }

    Ok(seen.iter().sum())
}

fn get_operations(input: &str) -> anyhow::Result<Operations> {
    let mut operations = Operations::default();

    let digits = regex::Regex::new(r"\[(\d)]")?;
    operations.digits = digits
        .captures_iter(input)
        .map(|d| d[1].parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let oct_pattern = regex::Regex::new(r"\[oct]")?;
    match oct_pattern.is_match(input) {
        true => operations.has_oct = true,
        false => operations.has_oct = false,
    }

    let bksp_pattern = regex::Regex::new(r"\[bksp]")?;
    match bksp_pattern.is_match(input) {
        true => operations.has_bksp = true,
        false => operations.has_bksp = false,
    }

    let multiply = regex::Regex::new(r"\[\*(\d)]")?;
    operations.multiply = multiply
        .captures_iter(input)
        .map(|c| c[1].parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;

    let divide = regex::Regex::new(r"\[/(\d)]")?;
    operations.divide = divide
        .captures_iter(input)
        .map(|c| c[1].parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;

    let swap = regex::Regex::new(r"\[(\d)->(\d)]")?;
    operations.swap = swap
        .captures_iter(input)
        .map(|c| -> Result<_, std::num::ParseIntError> {
            let from = c[1].parse::<i32>()?;
            let to = c[2].parse::<i32>()?;
            Ok((from, to))
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(operations)
}

#[test]
fn test_part_one() {
    let cases = [("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn test_part_two() {
    let cases = [("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
