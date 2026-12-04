
#[derive(Debug, Clone, Copy)]
enum Object {
    Tree,
    Ground
}

#[derive(Debug)]
struct Forest {
    grid: Vec<Vec<Object>>,
}

impl Forest {
    fn get_obect_at_coords(&self, x:usize, y:usize) -> Object {
        return self.grid[x][y];
    }

    fn from_string(data: String) -> Forest {
        let grid: Vec<Vec<Object>> = data.split('\n')
            .into_iter()
            .map(|row| {
                row.chars().map( |c| {
                        match c {
                            '.' => Object::Ground,
                            '#' => Object::Tree,
                            _ => todo!("why is there any other char in input?")
                        }
                    }
                ).collect()
            }
            ).collect();

        Forest { grid }
    }
}


static TEST_DATA: &'static str =
"#.###
.##.#
##.##
.#.#.
.##.#";


// Plan:
// for each spot on the grid, move from top left, to right then down.
// for each tree, walk incremental number of steps right until another tree appears
// // for each tree found, walk the same number of steps down from the first tree. if true,
// contineu to the final corner. square found. else, continue to the next right tree

pub fn main(input: String) {

    let data = input;
    let data = TEST_DATA;

    let data: Forest = Forest::from_string(data.to_owned());

    dbg!(data);

    // println!("{}", data);
}
