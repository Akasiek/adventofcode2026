use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

fn main() -> std::io::Result<()> {
    let mut file = File::open("src/bin/day1/input1.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut numbers: HashMap<i32, i32> = HashMap::new();

    for line in contents.lines() {
        println!("{}", line);
        let n: i32 = line.parse().unwrap();
        let v = &numbers.get(&n).copied();
        match v {
            Some(v) => {
                numbers.insert(n, v + 1);
            }
            None => {
                numbers.insert(n, 1);
            }
        }
    }

    let mut numbers: Vec<(i32, i32)> = numbers.into_iter().collect();

    // First part
    // numbers.sort_by_key(|&(_, val)| std::cmp::Reverse(val));

    // Second part
    numbers.sort_by_key(|&(_, val)| val);

    let mut res = 1;
    for place in 0..3 {
        let v = numbers[place].0;
        res = res * v;
    }

    println!("{}", res);

    Ok(())
}
