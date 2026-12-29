use std::env;
use std::fs;
use std::collections::VecDeque;
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let [_, part_arg, file_arg] = args.as_slice() else {
        return Err("Usage: program <1|2> <file_path>".into());
    };

    let part: u8 = part_arg
        .parse()
        .map_err(|_| format!("Invalid part argument: '{part_arg}'"))?;

    let content = fs::read_to_string(file_arg)?;

    // create graph of connections
    let graph = compile_graph(&content);

    let center_node = find_center_node(&graph);
    println!("{:?}", center_node);

    Ok(())
}

fn find_center_node<'a>(graph: &'a HashMap<&'a str, Vec<&'a str>>) -> Vec<&'a str> {
    if graph.is_empty() {
        return vec![];    
    }

    let mut dists = HashMap::new();
    let mut min_dist = usize::MAX;

    for &start in graph.keys() {
        let dist = bfs(graph, start);
        dists.insert(start, dist);
        min_dist = min_dist.min(dist);
    }

    dists
        .into_iter()
        .filter_map(|(node, dist)| (dist == min_dist).then_some(node))
        .collect()
}

fn bfs(graph: &HashMap<&str, Vec<&str>>, first_node: &str) -> usize {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
   
    dist.insert(first_node, 0);
    queue.push_back(first_node);

    let mut max_dist = 0;

    while let Some(u) = queue.pop_front() {
        let d = dist[u];

        if let Some(neighbors) = graph.get(u) {
            for &v in neighbors {
                if !dist.contains_key(v) {
                    dist.insert(v, d + 1);
                    max_dist = max_dist.max(d + 1);
                    queue.push_back(v);
                }
            }
        }
    }

    max_dist
}

fn compile_graph(content: &str) -> HashMap<&str, Vec<&str>> {
   let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();

    // 7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3
    for line in content.lines() {
        if let Some((key,values)) = line.split_once("-") {
            let vec: Vec<&str> = values.split(",").collect();
            for node in &vec {
                graph.entry(node).or_default().extend([key]);
            }
            graph.entry(key).or_default().extend(vec);
        }
    }

   graph
}
