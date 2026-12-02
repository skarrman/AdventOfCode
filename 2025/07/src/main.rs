use std::{
    collections::{HashMap, HashSet},
    env, fs,
};

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
struct Point {
    x: i64,
    y: i64,
}

fn get_data() -> (HashSet<Point>, Point) {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    let mut start = Point { x: 0, y: 0 };
    let splitters = file_contents
        .split("\n")
        .enumerate()
        .fold(HashSet::new(), |set, (y, line)| {
            line.chars().enumerate().fold(set, |mut _set, (x, d)| {
                let point = Point {
                    x: x as i64,
                    y: y as i64,
                };
                if d == 'S' {
                    start = point.clone();
                } else if d == '^' {
                    _set.insert(point);
                }
                _set
            })
        });
    (splitters, start)
}

fn part1() -> i64 {
    let (splitters, start) = get_data();
    let max_y = splitters.iter().map(|p| p.y).max().unwrap_or(0);
    let mut splits = 0;
    let mut beams = HashSet::new();
    beams.insert(start);
    for y in 0..=max_y {
        let mut new_beams = HashSet::new();
        for beam in beams.iter() {
            let below = Point {
                x: beam.x,
                y: beam.y + 1,
            };
            if splitters.contains(&below) {
                splits += 1;
                let left = Point {
                    x: beam.x - 1,
                    y: beam.y + 1,
                };
                let right = Point {
                    x: beam.x + 1,
                    y: beam.y + 1,
                };
                new_beams.insert(left);
                new_beams.insert(right);
            } else {
                new_beams.insert(below);
            }
        }
        beams = new_beams;
    }
    splits
}

fn part2() -> i64 {
    let (splitters, start) = get_data();
    let max_y = splitters.iter().map(|p| p.y).max().unwrap_or(0);
    let mut beams = HashMap::new();
    beams.insert(start, 1);
    for y in 0..=max_y {
        let mut new_beams = HashMap::new();
        for (beam, count) in beams.iter() {
            let below = Point {
                x: beam.x,
                y: beam.y + 1,
            };
            if splitters.contains(&below) {
                let left = Point {
                    x: beam.x - 1,
                    y: beam.y + 1,
                };
                let right = Point {
                    x: beam.x + 1,
                    y: beam.y + 1,
                };
                new_beams
                    .entry(left)
                    .and_modify(|e| *e += *count)
                    .or_insert(*count);
                new_beams
                    .entry(right)
                    .and_modify(|e| *e += *count)
                    .or_insert(*count);
            } else {
                new_beams
                    .entry(below)
                    .and_modify(|e| *e += *count)
                    .or_insert(*count);
            }
        }
        beams = new_beams;
    }
    beams.values().sum()
}

fn main() {
    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", part2()),
        _ => println!("{}", part1()),
    }
}
