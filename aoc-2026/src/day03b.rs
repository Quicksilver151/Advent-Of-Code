use std::{collections::{BTreeSet, HashSet}, fmt::Display, ops::{Add, AddAssign}, vec};

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone, Copy)]
struct Vec2 {
    x: isize,
    y: isize,
}
impl Vec2 {
    fn rotate(&self) -> Vec2{
        let x = -self.y;
        let y = self.x;

        Vec2 { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

#[derive(Debug, Clone, Copy)]
struct Tree {
    x: isize,
    y: isize,
}

impl Tree {
    fn get_direction_to_tree(&self, target: &Tree) -> Vec2 {
        let x = target.x - self.x;
        let y = target.y - self.y;
        let direction: Vec2 = Vec2 { x, y };

        direction
    }
    fn to_vec(&self) -> Vec2 {
        Vec2 { x: self.x, y: self.y }
    }
}

#[derive(Debug)]
struct Forest {
    trees: Vec<Tree>,
    size: Vec2,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square {
    corners: BTreeSet<Vec2>,
}

impl Display for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {

        let mut forest: Vec<Vec<char>> = vec![vec!['.'; self.size.x as usize]; self.size.y as usize];

        for tree in &self.trees {
            forest[tree.y as usize][tree.x as usize] = '#';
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
        let size: Vec2 = Vec2 {
            x: data.split('\n').count() as isize,
            y: data.find('\n').expect("no newline in dataset?") as isize,
        };

        let trees: Vec<Tree> = data.split('\n')
            .into_iter().enumerate()
            .flat_map(|(y, row)| { row.chars().enumerate()
                .filter_map( |(x, c)| {
                    match c {
                        '.' => {None},
                        '#' => Some(Tree {x: x as isize, y: y as isize}),
                        _ => todo!("why is there any other char in input?")
                    }
                }).collect::<Vec<Tree>>()
            }).collect();

        Forest { trees, size }
    }

    fn draw_square(&self, square: &Square) {
        let mut forest: Vec<Vec<char>> = vec![vec!['.'; self.size.x as usize]; self.size.y as usize];

        for corner in square.corners.iter() {
            forest[corner.y as usize][corner.x as usize] = '#';
        }

        let mut disp: String = "".to_owned();

        for row in forest {
            disp = format!("{disp}\n{}",row.iter().collect::<String>());
        }

        println!("{disp}")

    }

    fn is_tree(&self, position: &Vec2) -> bool {
        match self.trees.iter().find(|t| {t.x == position.x && t.y == position.y}) {
            Some(_) => true,
            None => false,
        }
    }

    fn get_squares(&self) -> Vec<Square> {
        let trees = self.trees.clone();
        let mut squares: Vec<Square> = vec![];
        for tree in trees.clone().into_iter() {

            for target in trees.clone().into_iter() {
                let mut direction: Vec2 = tree.get_direction_to_tree(&target);
                let corner1: Vec2 = tree.to_vec();
                let corner2: Vec2 = if self.is_tree(&(corner1 + direction.rotate())) { corner1 + direction.rotate() } else { continue;};
                let corner3: Vec2 = if self.is_tree(&(corner1 + direction)) { corner1 + direction } else { continue;};
                let corner4: Vec2 = if self.is_tree(&(corner1 + direction.rotate() + direction)) { corner1 + direction.rotate() + direction } else { continue;};

                let square: Square = Square { corners: BTreeSet::from([corner1, corner2, corner3, corner4]) };

                if square.corners.len() == 4{
                    squares.push(square);
                }

            }
        }

        squares
    }
}


// Plan:
// store tree as position. no ground. infinite world starting from 0,0 top left corner
// for each tree => check every other tree. get the vector direction to it. then transform it 90 degrees counter clockwise.
// find 4th corner from the 3rd. then if all 4 are found, add the square to a hashset (to remove duplicates)
// hashset format can be [Tree, Tree, Tree, Tree]. 4 elements, each with tree. gotta either make this data type work with sets or convert to a format that can.

static TEST_DATA: &'static str =
"
#######
#######
#######
#######
#######
#######
#######
";



pub fn main(input: String) {

    let data = input.trim();
    // let data = TEST_DATA.trim();

    let forest: Forest = Forest::from_string(data.to_owned());

    let squares: Vec<Square> = forest.get_squares();

    let squares = squares.into_iter().collect::<HashSet<Square>>().into_iter().collect::<Vec<Square>>();


    for square in squares.iter() {
        forest.draw_square(square);
    }
    let square_count = squares.len();

    println!("{forest}");
    println!("number of squares {square_count}");
}
