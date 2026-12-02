use std::{collections::HashSet, env, fs};

fn get_data() -> Vec<(i64, i64)> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .split(",")
        .map(|line| {
            let parts = line.split("-").collect::<Vec<&str>>();
            let x = parts[0].parse::<i64>().unwrap();
            let y = parts[1].parse::<i64>().unwrap();
            (x, y)
        })
        .collect()
}

fn binary_search(lower: i64, upper: i64, to_find: i64) -> bool {
    let mut low = lower;
    let mut high = upper;
    let mut mid;
    while low <= high {
        mid = (low + high) / 2;
        if mid == to_find {
            return true;
        } else if mid < to_find {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    false
}

fn max(a: usize, b: usize) -> usize {
    if a > b {
        a
    } else {
        b
    }
}

fn part1(ids: &Vec<(i64, i64)>) -> i64 {
    let mut sum = 0;
    for (x, y) in ids {
        let xs = x.to_string();
        let ys = y.to_string();
        let half_start = xs[..max(xs.len() / 2, 1)]
            .to_string()
            .parse::<i64>()
            .unwrap();
        let half_end = ys[..ys.len() / 2 + (ys.len() % 2)]
            .to_string()
            .parse::<i64>()
            .unwrap();

        for n in half_start..=half_end {
            let bogus_id = format!("{}{}", n, n).parse::<i64>().unwrap();
            if binary_search(*x, *y, bogus_id) {
                sum += bogus_id;
            }
        }
    }
    sum
}

fn part2(ids: &Vec<(i64, i64)>) -> i64 {
    let mut sum = 0;
    for (x, y) in ids {
        let mut found = HashSet::new();
        let xs = x.to_string();
        let ys = y.to_string();
        for i in 2..=ys.len() {
            let start_part = xs[..max(xs.len() / i, 1)]
                .to_string()
                .parse::<i64>()
                .unwrap();
            let mut end_part = ys[..max(ys.len() / i, 1)]
                .to_string()
                .parse::<i64>()
                .unwrap();

            let mut extended = false;
            if end_part < start_part {
                end_part *= 10;
                extended = true;
            }

            for n in start_part..=end_part {
                let bogus_id = n.to_string()[..if extended {
                    max(xs.len() / i, 1)
                } else {
                    n.to_string().len()
                }]
                    .repeat(i)
                    .parse::<i64>()
                    .unwrap();
                if binary_search(*x, *y, bogus_id) && !found.contains(&bogus_id) {
                    found.insert(bogus_id);
                    sum += bogus_id;
                }
            }
        }
    }
    sum
}

fn main() {
    let ids = get_data();

    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", part2(&ids)),
        _ => println!("{}", part1(&ids)),
    }
}
