use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
};

struct Path {
    next: String,
    path: Vec<String>,
}

fn get_data() -> HashMap<String, Vec<String>> {
    let path = "src/input.txt";
    let file_contents = fs::read_to_string(path).expect("Could not read file");
    file_contents
        .split("\n")
        .map(|line| {
            let parts = line.split(": ").collect::<Vec<&str>>();
            (
                String::from(parts[0]),
                parts[1]
                    .split(" ")
                    .map(|s| String::from(s))
                    .collect::<Vec<String>>(),
            )
        })
        .collect()
}

fn count_paths(
    devices: &HashMap<String, Vec<String>>,
    from: String,
    to: String,
    except_names: Vec<String>,
) -> usize {
    let mut queue = VecDeque::new();
    queue.push_back(Path {
        next: String::from(&from),
        path: vec![],
    });
    let mut paths = vec![];
    let except: HashSet<String> = except_names.into_iter().collect();

    while !queue.is_empty() {
        let next = queue.pop_front().unwrap();
        if next.next == to {
            paths.push(next.path);
            continue;
        }
        if except.contains(&next.next) {
            continue;
        }
        // if next == "out" {
        //     continue;
        // }
        for out in &devices[&next.next] {
            let mut path = next.path.clone();
            path.push(out.clone());
            queue.push_back(Path {
                next: out.clone(),
                path: path,
            });
        }
    }
    // println!("{} -> {} = {}", from, to, paths);
    paths.len()
}

fn main() {
    let data = get_data();

    match env::var("part") {
        Ok(part) if part == "part2" => println!(
            "{}",
            count_paths(
                &data,
                "svr".to_string(),
                "dac".to_string(),
                vec!["fft".to_string(), "out".to_string()]
            ) /*+ count_paths(
                  &data,
                  "dac".to_string(),
                  "fft".to_string(),
                  vec!["svr".to_string(), "out".to_string()]
              ) + count_paths(
                  &data,
                  "fft".to_string(),
                  "out".to_string(),
                  vec!["dac".to_string()]
              ) + count_paths(
                  &data,
                  "svr".to_string(),
                  "fft".to_string(),
                  vec!["dac".to_string(), "out".to_string()]
              ) + count_paths(
                  &data,
                  "fft".to_string(),
                  "dac".to_string(),
                  vec!["svr".to_string(), "out".to_string()]
              ) + count_paths(
                  &data,
                  "dac".to_string(),
                  "out".to_string(),
                  vec!["fft".to_string()]
              )*/
        ),
        _ => println!(
            "{}",
            count_paths(&data, "you".to_string(), "out".to_string(), vec![])
        ),
    }
}
