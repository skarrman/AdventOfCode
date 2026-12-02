use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    i64,
};

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
struct Point {
    x: i64,
    y: i64,
}

fn get_data() -> Vec<Point> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .split("\n")
        .enumerate()
        .map(|line| {
            let parts = line.1.split(",").collect::<Vec<&str>>();
            Point {
                x: parts[0].parse().unwrap(),
                y: parts[1].parse().unwrap(),
            }
        })
        .collect()
}

fn max(a: i64, b: i64) -> i64 {
    if a > b {
        a
    } else {
        b
    }
}

fn min(a: i64, b: i64) -> i64 {
    if a < b {
        a
    } else {
        b
    }
}

fn rec_size(c1: &Point, c2: &Point) -> i64 {
    ((c1.x - c2.x).abs() + 1) * ((c1.y - c2.y).abs() + 1)
}

fn part1(red_tiles: &Vec<Point>) -> i64 {
    let mut max_size = 0;
    for i in 0..red_tiles.len() {
        for j in (i + 1)..red_tiles.len() {
            let size = rec_size(&red_tiles[i], &red_tiles[j]);
            max_size = max(max_size, size);
        }
    }
    max_size
}

fn is_on_border(p: &Point, b1: &Point, b2: &Point) -> bool {
    b1.x == p.x && p.x == b2.x && (b1.y <= p.y && p.y <= b2.y || b2.y <= p.y && p.y <= b1.y)
        || b1.y <= p.y && p.y == b2.y && (b1.x <= p.x && p.x <= b2.y || b2.x <= p.x && p.x <= b1.y)
}

fn is_outside(p: &Point, start_x: i64, borders: &Vec<(&Point, &Point)>) -> bool {
    let mut hasher = DefaultHasher::new();
    let mut intersections = 0;
    let mut last_border = 0;
    for x in start_x..=p.x {
        let _p = Point { x: x, y: p.y };

        for (b1, b2) in borders {
            (b1, b2).hash(&mut hasher);
            let h = hasher.finish();
            println!("h: {:?}, {:?} = {}", b1, b2, h);

            if is_on_border(&_p, b1, b2) && h != last_border {
                println!("On border: ({},{})", x, p.y);
                intersections += 1;
                last_border = h;
            } else if last_border != 0 {
                last_border = 0;
            }
        }
    }
    intersections % 2 == 0
}

fn part2(red_tiles: &Vec<Point>) -> i64 {
    let mut max_size = 0;
    let mut borders = vec![];
    let mut start_x = i64::MAX;
    for pair in red_tiles.windows(2) {
        match pair {
            [p1, p2] => {
                start_x = min(start_x, min(p1.x, p2.x));
                borders.push((p1, p2))
            }
            _ => panic!(),
        }
    }
    for i in 0..red_tiles.len() {
        for j in (i + 1)..red_tiles.len() {
            let p1 = red_tiles[i].clone();
            let p2 = red_tiles[j].clone();
            let max_y = max(p1.y, p2.y);
            let min_y = min(p1.y, p2.y);
            let max_x = max(p1.x, p2.x);
            let min_x = min(p1.x, p2.x);
            let mut invalid = false;
            for y in min_y..=max_y {
                if invalid {
                    break;
                }
                for x in min_x..=max_x {
                    if is_outside(&Point { x, y }, start_x, &borders) {
                        println!("Outside: ({}, {})", x, y);
                        invalid = true;
                        break;
                    }
                }
            }
            if invalid {
                continue;
            }
            let size = rec_size(&p1, &p2);
            max_size = max(max_size, size);
        }
    }
    max_size
}

fn main() {
    let data = get_data();
    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", part2(&data)),
        _ => println!("{}", part1(&data)),
    }
}
