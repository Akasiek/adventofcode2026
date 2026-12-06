use std::collections::{HashMap, HashSet, VecDeque};

adventofcode2026::day_main!(part_one, part_two);

fn part_one(input: &str) -> anyhow::Result<i32> {
    let map = create_map(input)?;

    let (_, center) = map
        .keys()
        .filter_map(|&node| max_distance(node, &map).map(|distance| (distance, node)))
        .min()
        .ok_or_else(|| anyhow::anyhow!("No node reaches the entire graph"))?;

    Ok(center)
}

fn part_two(input: &str) -> anyhow::Result<i32> {
    let map = create_map(input)?;

    let mut positions = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);
    let mut occupied = positions.values().copied().collect();
    let mut answers = HashSet::new();

    find_positions(&map, &mut positions, &mut occupied, 2026, &mut answers);

    let mut answers = answers.into_iter();
    match (answers.next(), answers.next()) {
        (Some((x, y)), None) => println!("{x},{y}"),
        (None, _) => anyhow::bail!("No valid position for light 2026"),
        _ => anyhow::bail!("Light 2026 has more than one valid position"),
    }

    Ok(0)
}

fn create_map(input: &str) -> anyhow::Result<HashMap<i32, HashSet<i32>>> {
    let mut map: HashMap<i32, HashSet<i32>> = HashMap::new();

    for line in input.split_whitespace() {
        let (main, connections) = line.split_once("-").unwrap();
        let main = main.parse::<i32>()?;

        for conn in connections.split(',') {
            let conn = conn.parse::<i32>()?;
            map.entry(main).or_default().insert(conn);
            map.entry(conn).or_default().insert(main);
        }
    }
    Ok(map)
}

fn max_distance(start: i32, map: &HashMap<i32, HashSet<i32>>) -> Option<i32> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut seen = HashSet::from([start]);
    let mut farthest = 0;

    while let Some((node, distance)) = queue.pop_front() {
        farthest = distance;

        for &neighbor in &map[&node] {
            if seen.insert(neighbor) {
                queue.push_back((neighbor, distance + 1));
            }
        }
    }

    (seen.len() == map.len()).then_some(farthest)
}

type Point = (i32, i32);

fn find_positions(
    map: &HashMap<i32, HashSet<i32>>,
    positions: &mut HashMap<i32, Point>,
    occupied: &mut HashSet<Point>,
    target: i32,
    answers: &mut HashSet<Point>,
) {
    if positions.get(&target).is_some_and(|point| answers.contains(point)) {
        return;
    }

    if positions.len() == map.len() {
        if let Some(&point) = positions.get(&target) {
            answers.insert(point);
        }
        return;
    }

    let mut next: Option<(i32, Vec<Point>)> = None;

    for (&node, neighbors) in map {
        if positions.contains_key(&node) {
            continue;
        }

        let Some(&(x, y)) = neighbors.iter().find_map(|id| positions.get(id)) else {
            continue;
        };

        let options: Vec<Point> = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            .into_iter()
            .filter(|point| !occupied.contains(point))
            .filter(|&(px, py)| {
                neighbors
                    .iter()
                    .filter_map(|id| positions.get(id))
                    .all(|&(nx, ny)| (px - nx).abs() + (py - ny).abs() == 1)
            })
            .collect();

        if options.is_empty() {
            return;
        }

        if next.as_ref().is_none_or(|(_, best)| options.len() < best.len()) {
            next = Some((node, options));
        }
    }

    let Some((node, options)) = next else {
        return;
    };

    for point in options {
        positions.insert(node, point);
        occupied.insert(point);

        find_positions(map, positions, occupied, target, answers);

        positions.remove(&node);
        occupied.remove(&point);

        if answers.len() > 1 {
            break;
        }
    }
}

#[test]
fn test_part_one() {
    let cases = [(
        r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
    "#,
        6,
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
        r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
    "#,
        0,
    )];

    for (input, expected) in cases {
        let actual = part_two(input)
            .unwrap_or_else(|error| panic!("part_two failed for {input:?}: {error}"));

        assert_eq!(actual, expected, "input: {input:?}");
    }
}
