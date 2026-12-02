use std::{collections::HashSet, env, fs};

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
struct Point {
    x: i64,
    y: i64,
}

fn get_data() -> HashSet<Point> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .split("\n")
        .enumerate()
        .fold(HashSet::new(), |set, (y, line)| {
            line.chars().enumerate().fold(set, |mut _set, (x, d)| {
                if d == '@' {
                    _set.insert(Point {
                        x: x as i64,
                        y: y as i64,
                    });
                    _set
                } else {
                    _set
                }
            })
        })
}

fn main() {
    let mut data = get_data();
    let is_part_two = match env::var("part") {
        Ok(part) if part == "part2" => true,
        _ => false,
    };

    let mut accessible = 0;
    let mut changed = true;
    while changed {
        let mut can_be_accessed: HashSet<Point> = HashSet::new();
        for point in &data {
            let mut neighbors = 0;
            for y in vec![-1, 0, 1] {
                for x in vec![-1, 0, 1] {
                    if x == 0 && y == 0 {
                        continue;
                    }
                    let neighbor = Point {
                        x: point.x + x,
                        y: point.y + y,
                    };
                    if data.contains(&neighbor) {
                        neighbors += 1;
                    }
                }
            }
            if neighbors < 4 {
                can_be_accessed.insert(point.clone());
            }
        }
        accessible += can_be_accessed.len();
        changed = !can_be_accessed.is_empty();
        data.retain(|p| !can_be_accessed.contains(p));
        if !is_part_two {
            break;
        }
    }
    println!("{}", accessible)
}
