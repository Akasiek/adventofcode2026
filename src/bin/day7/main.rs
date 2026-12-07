use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

adventofcode2026::day_main!(part_one, part_two);

type Coords = (i32, i32);

#[derive(Debug, PartialEq, Eq, Hash)]
struct Point {
    key: String,
    desc: PointDesc,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum PointDesc {
    Direct(Coords),
    FromAnother(String, Coords),
    Between(String, String),
}

fn part_one(input: &str) -> anyhow::Result<Coords> {
    resolve_tree(input, "SHOVEL")
}

fn part_two(input: &str) -> anyhow::Result<Coords> {
    resolve_tree(input, "X")
}

fn get_point_from_line(line: &str) -> anyhow::Result<Option<Point>> {
    static DIRECT_PATTERN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?P<key>\w+) is at (?P<x>\d+),(?P<y>\d+)").unwrap());
    static FROM_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?P<key>\w+) is (?P<x>[+-]?\d+),(?P<y>[+-]?\d+) from (?P<from>\w+)").unwrap()
    });
    static BETWEEN_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?P<key>\w+) is between (?P<first>\w+) and (?P<second>\w+)").unwrap()
    });

    if let Some(captures) = DIRECT_PATTERN.captures(line) {
        let key = captures["key"].to_string();
        let x = captures["x"].parse::<i32>()?;
        let y = captures["y"].parse::<i32>()?;

        return Ok(Some(Point {
            key,
            desc: PointDesc::Direct((x, y)),
        }));
    }

    if let Some(captures) = FROM_PATTERN.captures(line) {
        let key = captures["key"].to_string();
        let from = captures["from"].to_string();
        let x = captures["x"].parse::<i32>()?;
        let y = captures["y"].parse::<i32>()?;

        return Ok(Some(Point {
            key,
            desc: PointDesc::FromAnother(from, (x, y)),
        }));
    }

    if let Some(captures) = BETWEEN_PATTERN.captures(line) {
        let key = captures["key"].to_string();
        let first = captures["first"].to_string();
        let second = captures["second"].to_string();

        return Ok(Some(Point {
            key,
            desc: PointDesc::Between(first, second),
        }));
    }

    Ok(None)
}

fn resolve_tree(input: &str, target: &str) -> anyhow::Result<Coords> {
    let points = input
        .lines()
        .map(get_point_from_line)
        .collect::<anyhow::Result<Vec<_>>>()?;
    let mut equations: Vec<_> = points.iter().flatten().map(Equation::from_point).collect();
    equations.sort_by_key(|equation| equation.terms.len());

    let mut pivots: HashMap<&str, Equation<'_>> = HashMap::new();
    for mut equation in equations {
        // Eliminate every other variable first so the target can be read directly.
        while let Some((&key, &coefficient)) = equation
            .terms
            .iter()
            .find(|&(&key, _)| key != target)
            .or_else(|| equation.terms.first_key_value())
        {
            if key == target {
                let (x, y) = equation.value;
                if x % coefficient != 0 || y % coefficient != 0 {
                    anyhow::bail!("Coordinates for {target} are not integers");
                }
                return Ok(((x / coefficient).try_into()?, (y / coefficient).try_into()?));
            }

            let Some(pivot) = pivots.get(key) else {
                pivots.insert(key, equation);
                break;
            };
            equation.eliminate(pivot, key);
        }
    }

    anyhow::bail!("Could not determine coordinates for {target}");
}

struct Equation<'a> {
    terms: BTreeMap<&'a str, i128>,
    value: (i128, i128),
}

impl<'a> Equation<'a> {
    fn from_point(point: &'a Point) -> Self {
        let (weight, references, (x, y)) = match &point.desc {
            PointDesc::Direct(coords) => (1, [None, None], *coords),
            PointDesc::FromAnother(from, offset) => (1, [Some(from.as_str()), None], *offset),
            PointDesc::Between(first, second) => {
                (2, [Some(first.as_str()), Some(second.as_str())], (0, 0))
            }
        };
        let mut terms = BTreeMap::from([(point.key.as_str(), weight)]);
        for reference in references.into_iter().flatten() {
            *terms.entry(reference).or_default() -= 1;
        }
        terms.retain(|_, coefficient| *coefficient != 0);

        Self {
            terms,
            value: (x.into(), y.into()),
        }
    }

    fn eliminate(&mut self, pivot: &Self, key: &str) {
        let coefficient = self.terms[key];
        let pivot_coefficient = pivot.terms[key];
        let divisor = gcd(coefficient, pivot_coefficient);
        let row_scale = pivot_coefficient / divisor;
        let pivot_scale = coefficient / divisor;

        for value in self.terms.values_mut() {
            *value *= row_scale;
        }
        for (&key, &value) in &pivot.terms {
            *self.terms.entry(key).or_default() -= value * pivot_scale;
        }
        self.terms.retain(|_, coefficient| *coefficient != 0);

        let x = self.value.0 * row_scale - pivot.value.0 * pivot_scale;
        let y = self.value.1 * row_scale - pivot.value.1 * pivot_scale;
        let divisor = self.terms.values().copied().fold(gcd(x, y), gcd);
        self.value = (x, y);
        if divisor > 1 {
            for value in self.terms.values_mut() {
                *value /= divisor;
            }
            self.value = (x / divisor, y / divisor);
        }
    }
}

fn gcd(mut left: i128, mut right: i128) -> i128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left.abs()
}

#[test]
fn test_part_one() {
    let cases = [(
        r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#,
        (10185, 13797),
    )];

    for (input, expected) in cases {
        let actual = part_one(input)
            .unwrap_or_else(|error| panic!("part_one failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}

#[test]
fn resolves_x_through_a_shared_endpoint() {
    let input = r#"A is at 10,20
B is at 14,24
WJP is between A and B
WJP is between PC and PQ
PC is -3,+2 from NG
D is -3,+2 from PQ
R is between NG and D
ROOT is between X and J
ROOT is between J and R"#;

    assert_eq!(part_two(input).unwrap(), (12, 22));
}
