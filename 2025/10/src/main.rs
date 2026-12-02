use std::{env, fs};

use good_lp::{
    constraint, default_solver, variable, Constraint, Expression, ProblemVariables, Solution,
    SolverModel, Variable,
};

#[derive(Debug)]
struct Machine {
    indicators: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    joltage: Vec<f64>,
}

fn get_data() -> Vec<Machine> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");

    file_contents
        .split("\n")
        .map(|line| {
            let parts = line.split(" ").collect::<Vec<&str>>();
            let indicators = parts[0]
                .replace("[", "")
                .replace("]", "")
                .chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => panic!(),
                })
                .collect::<Vec<bool>>();
            let mut i = 1;
            let mut buttons = vec![];
            while parts[i].starts_with("(") {
                buttons.push(
                    parts[i]
                        .replace("(", "")
                        .replace(")", "")
                        .split(",")
                        .map(|n| n.parse::<usize>().unwrap())
                        .collect::<Vec<usize>>(),
                );
                i += 1;
            }
            let joltage = parts[i]
                .replace("{", "")
                .replace("}", "")
                .split(",")
                .map(|n| n.parse::<f64>().unwrap())
                .collect::<Vec<f64>>();
            Machine {
                indicators,
                buttons,
                joltage,
            }
        })
        .collect()
}

fn combinations(buttons: &Vec<Vec<usize>>, max_presses: usize) -> Vec<Vec<Vec<usize>>> {
    assert!(max_presses > 0);
    let mut combs: Vec<Vec<Vec<usize>>> = buttons
        .clone()
        .windows(1)
        .map(|b| vec![b[0].clone()])
        .collect();
    for _ in 1..max_presses {
        let mut new_combs = vec![];
        for prev in combs.iter() {
            for b in buttons {
                let mut new = prev.clone();
                new.push(b.clone());
                new_combs.push(new);
            }
        }
        combs = new_combs;
    }
    combs
}

fn find_least_number_of_presses(machine: &Machine) -> usize {
    let mut min_presses = 1;
    loop {
        let press_combinations = combinations(&machine.buttons, min_presses);
        for presses in press_combinations {
            let mut display = vec![false; machine.indicators.len()];
            for button in presses {
                for ind in button {
                    display[ind] = !display[ind];
                }
            }
            if display == machine.indicators {
                return min_presses;
            }
        }
        min_presses += 1;
    }
}

fn find_least_number_of_presses_for_joltage(machine: &Machine) -> f64 {
    let mut problem_def = ProblemVariables::new();
    let buttons: Vec<Variable> =
        problem_def.add_vector(variable().min(0).integer(), machine.buttons.len());
    let objective: Expression = buttons.iter().sum();
    let constraints = machine
        .joltage
        .iter()
        .enumerate()
        .map(|(i, &e)| {
            constraint!(
                buttons
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| machine.buttons[*j].contains(&i))
                    .map(|(_, &b)| b)
                    .sum::<Expression>()
                    == e
            )
        })
        .collect::<Vec<Constraint>>();
    let solution = problem_def
        .minimise(objective)
        .using(default_solver)
        .with_all(constraints)
        .solve()
        .unwrap();
    for (i, b) in machine.buttons.iter().enumerate() {
        println!("{:?} {} times", b, solution.eval(buttons[i]));
    }
    solution.eval(buttons.iter().sum::<Expression>())
}

fn main() {
    let data = get_data();
    // println!("{:?}", data);

    match env::var("part") {
        Ok(part) if part == "part2" => println!(
            "{}",
            data.iter()
                .map(|m| find_least_number_of_presses_for_joltage(&m))
                .sum::<f64>()
        ),
        _ => println!(
            "{}",
            data.iter()
                .map(|m| find_least_number_of_presses(&m))
                .sum::<usize>()
        ),
    }
}
