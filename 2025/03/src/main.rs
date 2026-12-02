use std::{env, fs};

fn get_data() -> Vec<Vec<i64>> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .split("\n")
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as i64)
                .collect()
        })
        .collect()
}

fn find_first_max(data: &Vec<i64>, from: usize, to: usize) -> (usize, i64) {
    let mut max_index = from;
    let mut max_value = data[from];

    for (i, val) in data.iter().enumerate().skip(from).take(to - from) {
        if *val > max_value {
            max_value = *val;
            max_index = i;
        }
    }

    (max_index, max_value)
}

fn find_max(data: &Vec<i64>, digits: i64) -> i64 {
    let mut start = 0;
    let mut number = 0;
    for digit in (1..=digits).rev() {
        let (max_index, max_digit) = find_first_max(data, start, data.len() - digit as usize + 1);
        number = number * 10 + max_digit;
        start = max_index + 1;
    }

    number
}

fn part1(data: &Vec<Vec<i64>>) -> i64 {
    let mut total_output = 0;

    for row in data {
        total_output += find_max(row, 2);
    }
    total_output
}

fn part2(data: &Vec<Vec<i64>>) -> i64 {
    let mut total_output = 0;

    for row in data {
        total_output += find_max(row, 12);
    }
    total_output
}

fn main() {
    let data = get_data();

    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", part2(&data)),
        _ => println!("{}", part1(&data)),
    }
}
