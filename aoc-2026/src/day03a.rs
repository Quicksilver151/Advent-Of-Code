use std::fmt::Display;



#[derive(Debug, Clone, Copy)]
enum Object {
    Tree,
    Ground
}
impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::Tree => write!(f, "Tree"),
            Object::Ground => write!(f, "Ground"),
        }
    }
}

#[derive(Debug)]
struct Forest {
    grid: Vec<Vec<Object>>,
}

impl Forest {
    fn get_obect_at_coords(&self, x:usize, y:usize) -> Object {
        let (max_x, max_y) = self.get_dimensions();
        dbg!(max_x, max_y);
        if (x >= max_x || y >= max_y) { // treat out of bounds as ground
            return Object::Ground;
        } else {
            return self.grid[y][x];
        }
    }

    fn from_string(data: String) -> Forest {
        let grid: Vec<Vec<Object>> = data.split('\n')
            .into_iter()
            .map(|row| { row.chars()
                .map( |c| {
                    match c {
                        '.' => Object::Ground,
                        '#' => Object::Tree,
                        _ => todo!("why is there any other char in input?")
                    }
                }).collect()
            }).collect();

        Forest { grid }
    }

    fn get_dimensions(&self) -> (usize, usize) {
        (self.grid[0].iter().len(), self.grid.iter().len())
    }


    fn get_squares(&self) -> usize {

        let (max_x, max_y) = self.get_dimensions();

        let mut square_count = 0;

        for (y, row) in self.grid.iter().enumerate() {
            for (x, object) in row.iter().enumerate() {
                dbg!(object, x, y);

                match object {
                    Object::Tree => {
                        // for x to max x
                        for step in 0..max_x {
                            let top_right = self.get_obect_at_coords(x+step, y);
                            println!("Scanning for top right corner: {top_right} at {x} {y} {step}");

                            match top_right {
                                Object::Tree => {
                                    println!("FOUND!");
                                    let bottom_left = self.get_obect_at_coords(x, y+step);
                                    println!("Scanning for bottom left corner: {bottom_left}");

                                    match bottom_left {
                                        Object::Tree => {
                                            println!("FOUND!");
                                            let bottom_right = self.get_obect_at_coords(x+step, y+step);
                                            println!("Scanning for bottom right corner: {bottom_right}");

                                            match bottom_right {
                                                Object::Tree => {
                                                    println!("FOUND!");
                                                    if step > 0 {
                                                        square_count += 1;
                                                        println!("found square at top left corner: {x} {y}, size: {step}");
                                                        render_square(x, y, max_x, max_y, step);
                                                    }
                                                },
                                                Object::Ground => {},
                                            }
                                        },
                                        Object::Ground  => {},
                                    }
                                }
                                Object::Ground => {}
                            }
                        }
                    }
                    Object::Ground => {}
                }
            }
        }

        square_count
    }

}


static TEST_DATA: &'static str =
"
#####
#####
#####
#####
#####
";


fn render_square(corner_x:usize, corner_y:usize, max_x:usize, max_y:usize, size:usize) {
    for y in 0..max_y {
        for x in 0..max_x {
            if corner_x == x && corner_y == y {
                print!("#")
            }
            else if corner_x+size == x && corner_y+size == y{
                print!("#")
            }
            else if corner_x+size == x && corner_y == y{
                print!("#")
            }
            else if corner_x == x && corner_y+size == y{
                print!("#")
            }
            else {
                print!(".");
            }
        }
        println!("");
    }

}

// Plan:
// for each spot on the grid, move from top left, to right then down.
// for each tree, walk incremental number of steps right until another tree appears
// // for each tree found, walk the same number of steps down from the first tree. if true,
// contineu to the final corner. square found. else, continue to the next right tree

pub fn main(input: String) {


    let data = input.trim();
    // let data = TEST_DATA.trim();

    let forest: Forest = Forest::from_string(data.to_owned());

    let squares: usize = forest.get_squares();

    println!("{}", squares);
}
