use adventofcode2026::utils;
use std::collections::HashMap;
use std::path::Path;
use anyhow::Result;

enum SortDir {
    Asc,
    Desc,
}

fn main() -> Result<()> {
    let input = utils::read_input()?;

    utils::run_part("Part First", || part_one(&input).unwrap());
    utils::run_part("Part Two", || part_two(&input).unwrap());

    Ok(())
}

fn part_one(input: &str) -> Result<u32> {
    let nums: Vec<(u32, u32)> = count_nums(input)?.into_iter().collect();
    Ok(multiply(sort(nums, SortDir::Desc)))
}

fn part_two(input: &str) -> Result<u32> {
    let nums: Vec<(u32, u32)> = count_nums(input)?.into_iter().collect();
    Ok(multiply(sort(nums, SortDir::Asc)))
}

fn count_nums(input: &str) -> Result<HashMap<u32, u32>> {
    let mut numbers: HashMap<u32, u32> = HashMap::new();

    for line in input.split_whitespace() {
        let n: u32 = line.parse()?;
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

    Ok(numbers)
}

fn sort(mut nums: Vec<(u32, u32)>, dir: SortDir) -> Vec<(u32, u32)> {
    match dir {
        SortDir::Asc => {
            nums.sort_by_key(|&(_, val)| val);
        }
        SortDir::Desc => {
            nums.sort_by_key(|&(_, val)| std::cmp::Reverse(val));
        }
    }

    nums
}


fn multiply(nums: Vec<(u32, u32)>) -> u32 {
    let mut res = 1;
    for place in 0..3 {
        let v = nums[place].0;
        res = res * v;
    }

    res
}