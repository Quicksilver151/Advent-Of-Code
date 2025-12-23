use std::fmt;

static TEST_DATA: &'static str =
"..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

// minesweeper?


// create a 2d grid
// for each pos, get 8 adjacent positions. count number of @
// enum none,roll. 
// iterate through all positions and find Rolls with less than 4 (1,2,3) number of rolls
// // same thing except rinse and repeat

#[derive(Debug)]
enum Object {
    None,
    Roll,
}

#[derive(Debug)]
struct Grid {
    data: Vec<Vec<Object>>,
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.data {
            for col in row {
                match col {
                    Object::None => write!(f, "."),
                    Object::Roll => write!(f, "@"),
                    _ => write!(f, "?"),
                };
            }
            write!(f, "\n");
        }
        Ok(())
    }
}

impl Grid {
    fn new() -> Grid {
        Grid {
            data: Vec::new(),
        }
    }

    fn get_dimensions(&self) -> (usize, usize) {
        let x = self.data[0].len();
        let y = self.data.len();

        return (x, y);
    }

    fn count_neighbors(&self, i: usize) -> usize {

        let mut count: usize = 0;

        let (dx, dy) = self.get_dimensions();

        let target_x:isize = i as isize % dx as isize;
        let target_y:isize = i as isize / dx as isize;

        match self.data[target_y as usize][target_x as usize] {
            Object::None => return 100, // lmao
            _ => {}
        }

        let neighbor_offsets = [
            (target_x - 1, target_y),
            (target_x, target_y - 1),
            (target_x, target_y + 1),
            (target_x + 1, target_y),
            (target_x - 1, target_y - 1),
            (target_x - 1, target_y + 1),
            (target_x + 1, target_y - 1),
            (target_x + 1, target_y + 1),
        ];
        for (x, y) in neighbor_offsets {
            if x < 0 || y < 0  || x as usize >= dx || y as usize >= dy {
                continue
            }
            let x = x as usize;
            let y = y as usize;
            match self.data[y][x] {
                Object::Roll => {count += 1},
                _ =>{}
            }
        }

        return count;
    }

    fn from_string(s: &str) -> Grid {

        let rows: Vec<&str>  = s.split("\n").collect();

        let mut data: Vec<Vec<Object>> = vec![];

        for row in rows {

            let data_row: Vec<Object> = row.chars().map(|x| match x {
                '@' => Object::Roll,
                _ => Object::None
            }).collect();

            data.push(data_row);
        }

        return Grid {
            data,
        }
    }
}

pub fn main(input: String) {

    let data = &input.trim();
    // let data = TEST_DATA;

    let mut grid = Grid::from_string(data);

    let mut under_3: usize = 0;

    let (dx, dy) = grid.get_dimensions();
    let size = dx*dy;


    let mut prev_count = 0;
    while true {

        // println!("{}", grid);


        for i in 0..size {

            // if (i % dx) == 0 { println!("")}

            let count = grid.count_neighbors(i);
            if count < 4 {
                under_3 += 1;
                grid.data[i/dx][i%dx] = Object::None;

                // print!("x");
            }else {
                // print!(".");
            }
        }

        if prev_count == under_3 {
            break;
        }
        prev_count = under_3;

    }

    println!("{}", under_3);
}
