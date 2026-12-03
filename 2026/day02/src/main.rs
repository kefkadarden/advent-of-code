use std::env;
use std::fs;
use std::error::Error;
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let [_, part_arg, file_arg] = args.as_slice() else {
        return Err("Usage: program <1|2> <file_path>".into());
    };

    let _part: u8 = part_arg
                .parse()
                .map_err(|_| format!("Invalid part argument: '{part_arg}'"))?;

    let mut contents = fs::read_to_string(file_arg)?;
    contents = contents.replace("\n","");
    if _part == 2 {
        contents = optimize_waypoints(contents);
    }

    println!("Answer: {}", process_waypoints(&contents));

    Ok(())
}

fn optimize_waypoints(mut steps: String) -> String {
    let mut new_waypoints: String = "".into();
    let options: String = build_waypoint_options();

    //Get distinct options in waypoint steps.
    //Get max distance of those options
    //insert that waypoint char into new_waypoints
    //Continue until no more chars in steps

    loop {
        let distinct_steps: HashSet<char> = steps.chars().filter(|c| c.is_alphabetic()).collect();
        
        let mut max_dist_char: char = char::default();
        let mut max_distance: usize = 0;
        for step in distinct_steps {
            let dist: usize = find_distance(step, &options);
            if dist > max_distance {
                max_dist_char = step;
                max_distance = dist;
            }
        }

        //println!("Max distance: {}, Max Distance Char: {}", max_distance,max_dist_char);

        new_waypoints.push(max_dist_char);
        if let Some(idx) = steps.find(max_dist_char) {
                steps.remove(idx);
            }
        
        if steps.is_empty() {
            break;
        }
    }
    //println!("{}", new_waypoints);

    new_waypoints
}

fn find_distance(step: char, options: &str) -> usize {
    let charpos: usize = options.chars().enumerate().skip(1).find(|&(_,c)| c == step).map(|(i, _)| i).unwrap_or_default();
    charpos
}

fn process_waypoints(steps: &str) -> usize{
    let mut distance: usize= 0;
    let mut cur_pos:usize;
    let mut options: String = build_waypoint_options();
    
    
    for step in steps.chars() {
        let charpos: usize = find_distance(step,&options); 
        distance += charpos;
        cur_pos = charpos;

        //println!("Step: {}, Distance: {}, Current Pos: {}", step, distance, cur_pos);

        //Remove the characters from start of options string up to current position.
        //This is so that the character index for next position will give distance to be added.
        if let Some((byte_index, _)) = options.char_indices().nth(cur_pos) {
            options.drain(..byte_index);
        }

    }

    distance
}

fn build_waypoint_options() -> String {
    "roygbv".repeat(9999)
}
