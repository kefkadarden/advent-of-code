use std::env;
use std::fs;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {

    let args: Vec::<String> = env::args().collect();

    let [_, part_arg, file_arg ] = args.as_slice() else {
        return Err("Usage: program <1|2> <file_name>".into());
    };

    let _part: u8 = part_arg
                .parse()
                .map_err(|_| format!("Invalid part argument: '{part_arg}'"))?;

    let contents = fs::read_to_string(file_arg)?;
    
    if _part == 2 {
        println!("Answer: {}", process_squares(contents, true))
    } else {
        println!("Answer: {}", process_squares(contents, false));
    }

    Ok(())
}

fn process_squares(s_content: String, allow_diag: bool) -> String {
    //Convert String to 2-dim array held in 1-dim Vec 
    //      Use row*width + col to access elements.
    //Start in upper left corner "A"
    //If not # then continue to next cell.
    //Find next "#" to right "B" and record distance
    //Find next "#" down from "A" - "C" using A-B distance.
    //Find next "#" down and cross from "A" - "D" using A-B = A-C distance. 
    //If "#" found at all B,C,D locations then record square. 
    //Move to next cell to right of "A" repeat steps going left->right. Skip last column. 
    //Move to next row and continue steps left->right until next to last row
    //Total number of squares found.
    /*
     *  #(A)-------#(B)
     *  |           |
     *  |           |
     *  |           |
     *  #(C)-------#(D)
     */
    
    let grid: Grid = convert_string_to_grid(s_content);

    let mut count_squares: usize = 0;

    for y in 0..grid.height {
        for x in 0..grid.width {
            let Some(node) = grid.get_tree_at(x,y) else {
                continue;
            };

            let square_count = find_squares_from(&grid, node, allow_diag);
            //println!("Squares for ({} {}): {}", x, y, square_count);
            count_squares += square_count;
        }
    }


    count_squares.to_string()
}

#[derive(Clone, Debug)]
struct Node {
    pub pos_x: i32,
    pub pos_y: i32,
    pub value: String,
}

#[derive(Debug)]
struct Grid {
    pub width : i32,
    pub height: i32,
    grid: Vec::<Node>,
}

impl Grid {
    pub fn new(width: i32, height: i32, grid: Vec::<Node>) -> Self {
        Self { width, height, grid }
    }
    
    pub fn get_grid_node(&self, x: i32, y: i32) -> Option<&Node> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let idx = (y * self.width + x) as usize;
        self.grid.get(idx)
    }

    fn get_tree_at(&self, x: i32, y: i32) -> Option<&Node> {
        let node = self.get_grid_node(x, y)?;
        if node.is_tree() {
            Some(node)
        } else {
            None
        }
    }
}

impl Node {
    pub fn new(pos_x: i32, pos_y: i32, value: String) -> Self {
        Self { pos_x, pos_y, value }
    }

    pub fn is_tree(&self) -> bool {
        self.value == "#"
    }
}

fn find_squares_from<'a>(grid: &'a Grid, top_left: &'a Node, allow_diag: bool) -> usize {
    let mut squares = Vec::new();
   
    // Limit y to just the current row if diagonals aren't allowed
    let max_y = if allow_diag {
        grid.height
    } else {
        top_left.pos_y + 1
    };

    for y in top_left.pos_y..max_y {
        for x in (top_left.pos_x+1)..grid.width {
            let Some(top_right) = grid.get_tree_at(x,y) else {
                continue;
            };

            let dx = top_right.pos_x - top_left.pos_x;
            let dy = top_right.pos_y - top_left.pos_y;

            // If bottom_left goes off the left edge, or bottom_right goes off the bottom edge, skip!
            if top_left.pos_x - dy < 0 || top_left.pos_y + dx + dy >= grid.height {
                continue;
            }
            let Some(bottom_right) = grid.get_tree_at(top_right.pos_x - dy, top_right.pos_y + dx) else {
                continue;
            };

            let Some(bottom_left) = grid.get_tree_at(bottom_right.pos_x - dx, bottom_right.pos_y - dy) else {
                continue;
            };

            squares.push([top_left, top_right, bottom_right, bottom_left]);
        }
    }
    //println!("Squares for ({},{}): {:?}", top_left.pos_x, top_left.pos_y,squares);
    squares.len()
}

fn convert_string_to_grid(s_content: String) -> Grid {
    let width: usize = s_content.lines().next().expect("WIDTH").trim_end().len();
    let height: usize = s_content.lines().count();
    let mut grid_nodes = Vec::<Node>::new();

    let mut x: i32;
    for (y,line) in s_content.lines().enumerate() {
        x = 0;
        for c in line.chars() {
            grid_nodes.push(Node::new(x,y.try_into().unwrap(),c.to_string()));
            x+=1;
        }
    }
    Grid::new(width.try_into().unwrap(),height.try_into().unwrap(), grid_nodes)
}
