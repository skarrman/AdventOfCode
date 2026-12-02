use std::{
    collections::{HashMap, HashSet},
    env, fs,
};

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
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
                z: parts[2].parse().unwrap(),
            }
        })
        .collect()
}

fn distance(a: &Point, b: &Point) -> f64 {
    (((a.x - b.x).pow(2) + (a.y - b.y).pow(2) + (a.z - b.z).pow(2)) as f64).sqrt()
}

fn part1(points: &Vec<Point>) {
    let mut distances = vec![];
    let mut junction_box_membership: HashMap<Point, usize> = HashMap::new();
    let mut junction_boxes: Vec<HashSet<Point>> = vec![];

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let dist = distance(&points[i], &points[j]);
            distances.push((dist, points[i].clone(), points[j].clone()));
        }
    }
    distances.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

    let mut last = 0;
    let mut iteration = 0;
    while !distances.is_empty() {
        if iteration == 1_000 {
            let mut sizes = junction_boxes
                .iter()
                .map(|p| p.len())
                .collect::<Vec<usize>>();
            sizes.sort();
            sizes.reverse();
            let part1_res: usize = sizes.iter().take(3).product();
            println!("{}", part1_res);
        }

        let (_, p1, p2) = distances.pop().unwrap();

        match (
            junction_box_membership.contains_key(&p1),
            junction_box_membership.contains_key(&p2),
        ) {
            (false, false) => {
                last = p1.x * p2.x;
                let mut junction = HashSet::new();
                junction.insert(p1.clone());
                junction.insert(p2.clone());
                junction_boxes.push(junction);
                junction_box_membership.insert(p1, junction_boxes.len() - 1);
                junction_box_membership.insert(p2, junction_boxes.len() - 1);
            }
            (true, false) => {
                last = p1.x * p2.x;
                let junction_id = junction_box_membership[&p1];
                junction_boxes[junction_id].insert(p2.clone());
                junction_box_membership.insert(p2, junction_id);
            }
            (false, true) => {
                last = p1.x * p2.x;
                let junction_id = junction_box_membership[&p2];
                junction_boxes[junction_id].insert(p1.clone());
                junction_box_membership.insert(p1, junction_id);
            }
            (_, _) if junction_box_membership[&p1] != junction_box_membership[&p2] => {
                last = p1.x * p2.x;
                let junction_id = junction_box_membership[&p1];
                let junction_to_move = junction_boxes[junction_box_membership[&p2]].clone();
                junction_boxes[junction_box_membership[&p2]].clear();
                for j in junction_to_move.iter() {
                    junction_boxes[junction_id].insert(j.clone());
                    junction_box_membership.insert(j.clone(), junction_id);
                }
            }
            _ => {}
        }
        iteration += 1;
    }
    println!("{}", last);
}

fn main() {
    let data = get_data();

    part1(&data);
}
