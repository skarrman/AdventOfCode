use std::{collections::HashMap, env, fs};

#[derive(Debug)]
enum Op {
    Add,
    Mul,
}

fn read_normal_numbers() -> (HashMap<usize, Vec<i64>>, Vec<Op>) {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    let rows = file_contents.split("\n");
    let mut groups = HashMap::new();
    rows.clone()
        .take_while(|row| !row.contains("+"))
        .for_each(|row| {
            row.split(" ")
                .filter(|s| !s.is_empty())
                .enumerate()
                .for_each(|(i, num)| groups.entry(i).or_insert(vec![]).push(num.parse().unwrap()))
        });
    let ops = rows
        .last()
        .unwrap()
        .split(" ")
        .filter(|s| !s.is_empty())
        .map(|s| match s {
            "+" => Op::Add,
            "*" => Op::Mul,
            _ => panic!("Unknown operation"),
        })
        .collect::<Vec<Op>>();
    (groups, ops)
}

fn part1() -> i64 {
    let (groups, ops) = read_normal_numbers();
    let mut grand_sum = 0;

    for (i, op) in ops.iter().enumerate() {
        grand_sum += match op {
            Op::Add => groups.get(&i).unwrap().iter().sum::<i64>(),
            Op::Mul => groups.get(&i).unwrap().iter().product::<i64>(),
        };
    }
    grand_sum
}

fn parse(s: &String) -> i64 {
    s.trim_end_matches('+')
        .trim_end_matches('*')
        .trim()
        .parse()
        .unwrap()
}

fn part2() -> i64 {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    let mut grand_sum = 0;
    let rows = file_contents
        .split("\n")
        .map(|s| s.chars().rev().collect::<String>())
        .collect::<Vec<String>>();
    let mut numbers = vec![];
    for i in 0..rows[0].len() {
        let column = rows
            .iter()
            .map(|row| row.chars().nth(i).unwrap())
            .collect::<String>();

        if column.trim().is_empty() {
            continue;
        }

        numbers.push(parse(&column));
        if column.ends_with('+') {
            grand_sum += numbers.iter().sum::<i64>();
            numbers.clear();
        } else if column.ends_with('*') {
            grand_sum += numbers.iter().product::<i64>();
            numbers.clear();
        }
    }
    grand_sum
}

fn main() {
    match env::var("part") {
        Ok(part) if part == "part2" => println!("{}", part2()),
        _ => println!("{}", part1()),
    }
}
