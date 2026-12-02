use std::env;
use std::fs;
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    
    let  [_, part_arg, file_arg] = args.as_slice() else {
        return Err("Usage: program <1|2> <file_path>".into());
    };

    let part: u8 = part_arg
            .parse()
            .map_err(|_| format!("Invalid part argument: '{part_arg}'"))?;

    let descending = match part {
        1 => true,
        2 => false,
        _ => return Err(format!("Part must be 1 or 2, got {part}").into()),
    };

    let contents = fs::read_to_string(file_arg)?;
    println!("Answer: {}", process_ids(&contents, descending));

    Ok(())
}

fn process_ids(ids: &str, rev: bool) -> i64 {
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
