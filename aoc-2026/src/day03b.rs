



struct Tree {
    x: usize,
    y: usize,
}

struct Forest {
    trees: Vec<Tree>,
}

impl Forest {
    fn from_string(data: String) -> Forest {
        todo!();
    }

    fn get_squares(self) -> usize {
        todo!();
    }
}


// Plan:
// store tree as position. no ground. infinite world starting from 0,0 top left corner
// for each tree => check every other tree. get the vector direction to it. then transform it 90 degrees clockwise.
// find 4th corner from the 3rd. then if all 4 are found, add the square to a hashset (to remove duplicates)
// hashset format can be [Tree, Tree, Tree, Tree]. 4 elements, each with tree. gotta either make this data type work with sets or convert to a format that can.

static TEST_DATA: &'static str =
"
#####
#####
#####
#####
#####
";



pub fn main(input: String) {


    let data = input.trim();
    let data = TEST_DATA.trim();

    let forest: Forest = Forest::from_string(data.to_owned());

    let squares: usize = forest.get_squares();

    println!("{}", squares);
}
