use std::{env, fs};

fn get_data() -> (Vec<(i64, i64)>, Vec<i64>) {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    let parts = file_contents.split("\n\n").collect::<Vec<&str>>();
    let set = parts[0]
        .split('\n')
        .map(|line| {
            let nums = line.split('-').collect::<Vec<&str>>();
            let start: i64 = nums[0].parse().unwrap();
            let end: i64 = nums[1].parse().unwrap();
            (start, end)
        })
        .collect();
    let vec = parts[1]
        .split('\n')
        .map(|line| line.parse::<i64>().unwrap())
        .collect::<Vec<i64>>();

    (merge_ranges(set), vec)
}

fn merge_ranges(input: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut sorted_ranges = input.clone();
    sorted_ranges.sort_by_key(|k| k.0);

    let mut merged: Vec<(i64, i64)> = Vec::new();
    for range in sorted_ranges {
        if let Some(last) = merged.last_mut() {
            if range.0 <= last.1 {
                last.1 = last.1.max(range.1);
            } else {
                merged.push(range);
            }
        } else {
            merged.push(range);
        }
    }
    merged
}

fn is_fresh(ranges: &Vec<(i64, i64)>, ingredient: i64) -> bool {
    for (start, end) in ranges {
        if ingredient >= *start && ingredient <= *end {
            return true;
        }
    }
    false
}

fn count_fresh_ingredients(ranges: &Vec<(i64, i64)>, ingredients: &Vec<i64>) -> usize {
    let mut fresh_count = 0;
    for ingredient in ingredients {
        if is_fresh(ranges, *ingredient) {
            fresh_count += 1;
        }
    }
    fresh_count
}

fn count_all_fresh(ranges: &Vec<(i64, i64)>) -> i64 {
    ranges
        .iter()
        .fold(0, |sum, (start, end)| sum + (end - start) + 1)
}

fn main() {
    let (all_fresh, ingredients) = get_data();

    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", count_all_fresh(&all_fresh)),
        _ => println!("{}", count_fresh_ingredients(&all_fresh, &ingredients)),
    }
}
