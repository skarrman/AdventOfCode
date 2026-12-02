use std::{env, fs};

fn get_data() -> Vec<i32> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .replace("L", "-")
        .replace("R", "")
        .split("\n")
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

fn count_stay_at_zero(rotations: &Vec<i32>) -> i32 {
    let mut pos = 50;
    let mut zeros = 0;
    for rotation in rotations {
        pos += rotation;
        pos %= 100;
        if pos == 0 {
            zeros += 1;
        }
    }
    zeros
}

fn count_passed_zeros(rotations: &Vec<i32>) -> i32 {
    let mut pos = 50;
    let mut passed_zeros = 0;
    for &rotation in rotations {
        let laps = if rotation.abs() <= 100 {
            0
        } else {
            rotation.abs() / 100
        };
        let remainder = rotation % 100;
        if pos != 0 && (pos + remainder <= 0 || pos + remainder >= 100) {
            passed_zeros += 1;
        }
        passed_zeros += laps;
        pos += rotation;
        pos = (pos % 100 + 100) % 100;
    }
    passed_zeros
}

fn main() {
    let rotations = get_data();

    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", count_passed_zeros(&rotations)),
        _ => println!("{}", count_stay_at_zero(&rotations)),
    }
}
