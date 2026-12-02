use std::env;
use std::fs;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 {
        let part = match args[1].parse::<i32>() {
            Ok(num) => num,
            Err(e) => {
                eprintln!("ERROR: Invalid part argument {:?} -> reason: {:?}", args[1], e);
                return;
            }
        };

        let Ok(file) = args[2].parse::<String>() else {
            eprintln!("ERROR: Invalid file path argument {:?}", args[2]);
            return;
        };

        if part == 1 {
            pt1(file);
        } else if part == 2 {
            pt2(file);
        } else {
            eprintln!("ERROR: Invalid part argument {}", part);
        }
    }
}

fn read_file_contents(file: String) -> Option<String> {
    match fs::read_to_string(file) {
        Ok(content) => Some(content),
        Err(_) => None,
    }
}

fn pt1(file: String) {
   let contents: Option<String> = read_file_contents(file);

   if let Some(content) = contents {
        println!("{:?}", content);
        println!("Answer: {:?}",process_ids(content,true));
   }
}

fn pt2(file: String) {
   let contents: Option<String> = read_file_contents(file);

   if let Some(content) = contents {
        println!("{:?}", content);
        println!("Answer: {:?}",process_ids(content,false));
   }
}

fn process_ids(ids: String, rev: bool) -> i64 {
    let mut counts = HashMap::new();

    for id in ids.lines().filter_map(|line| line.trim().parse::<i64>().ok()) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<_> = counts.into_iter().collect();
    sorted_counts.sort_by(|a, b| {
        if rev {
            b.1.cmp(&a.1) // Descending (highest counts first)
        } else {
            a.1.cmp(&b.1) // Ascending (lowest counts first)
        }
    });

    sorted_counts.into_iter().take(3).map(|(key, _)| key).product()
}
