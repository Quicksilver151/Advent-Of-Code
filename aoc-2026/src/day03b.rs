use std::fmt::Display;

#[derive(Debug)]
struct Size {
    x: usize,
    y: usize,
}

#[derive(Debug)]
struct Tree {
    x: usize,
    y: usize,
}

#[derive(Debug)]
struct Forest {
    trees: Vec<Tree>,
    size: Size,
}

impl Display for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {

        let mut forest: Vec<Vec<char>> = vec![vec!['.'; self.size.x]; self.size.y];

        for tree in &self.trees {
            forest[tree.y][tree.x] = '#';
        }

        let mut disp: String = "".to_owned();

        for row in forest {
            disp = format!("{disp}\n{}",row.iter().collect::<String>());
        }

        write!(f, "{disp}")
    }
}

impl Forest {
    fn from_string(data: String) -> Forest {
        let size: Size = Size {
            x: data.split('\n').count(),
            y: data.find('\n').expect("no newline in dataset?"),
        };

        let trees: Vec<Tree> = data.split('\n')
            .into_iter().enumerate()
            .flat_map(|(y, row)| { row.chars().enumerate()
                .filter_map( |(x, c)| {
                    match c {
                        '.' => {None},
                        '#' => Some(Tree {x, y}),
                        _ => todo!("why is there any other char in input?")
                    }
                }).collect::<Vec<Tree>>()
            }).collect();

        Forest { trees, size }
    }

    fn get_squares(self) -> usize {
        for tree in self.trees.iter() {
            
        }

        0
    }
}


// Plan:
// store tree as position. no ground. infinite world starting from 0,0 top left corner
// for each tree => check every other tree. get the vector direction to it. then transform it 90 degrees clockwise.
// find 4th corner from the 3rd. then if all 4 are found, add the square to a hashset (to remove duplicates)
// hashset format can be [Tree, Tree, Tree, Tree]. 4 elements, each with tree. gotta either make this data type work with sets or convert to a format that can.

static TEST_DATA: &'static str =
"
#.###
.##.#
##.##
.#.#.
.##.#
";



pub fn main(input: String) {


    let data = input.trim();
    let data = TEST_DATA.trim();

    let forest: Forest = Forest::from_string(data.to_owned());
    // let forest: Forest = Forest { trees: vec![Tree{x:10,y:3}, Tree{x:0, y:2}], size: Size { x: 30, y: 30 } };

    println!("");
    println!("{forest}");

    // let squares: usize = forest.get_squares();

    // println!("{}", squares);
}
