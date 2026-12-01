
static TEST_DATA: &'static str =
".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Object {
    Source,
    Beam,
    Splitter,
    None,
}

impl std::fmt::Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::None     => write!(f, "."),
            Object::Beam     => write!(f, "|"),
            Object::Splitter => write!(f, "^"),
            Object::Source   => write!(f, "S"),
        }
    }
}

#[derive(Debug)]
struct Manifold {
    grid: Vec<Vec<Object>>
}

impl std::fmt::Display for Manifold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output: String = String::new();
        for (i, row) in self.grid.iter().enumerate() {
            for obj in row {
                output += &obj.to_string();
            }
            if self.grid.len()-1 != i {
                output.push('\n');
            }
        }
        write!(f, "{output}")
    }
}

impl Manifold {
    fn from_string(string: String) -> Manifold {
        let mut grid: Vec<Vec<Object>> = vec![];

        for line in string.split('\n') {

            let mut row: Vec<Object> = vec![];

            for char in line.chars() {

                let object: Object = match char {
                    'S' => Object::Source,
                    '^' => Object::Splitter,
                    '|' => Object::Beam,
                    '.' => Object::None,
                    _   => todo!("wtf"),
                };

                row.push(object);
            }

            grid.push(row);
        }

        Manifold { grid }
    }


    fn simulate_and_count_splits(&mut self) -> usize {

        let mut split_counter: usize = 0;

        // Get position of Source
        // Go to next column.
        // Replace None at position of source in the column with Beam.
        // Go to next column.
        // Check for positions of beams.
        // If splitter at a position of beam, then get splitter position (keep track of how many
        // Times this happens).
        // Replace the position of splitter +- 1 below the next column. Repeat.
        // Also if below beam is none, continue beam.

        let source_pos: usize = self.grid[0].iter_mut().position(|o| o == &mut Object::Source).unwrap();

        self.grid[1][source_pos] = Object::Beam;

        let mut beams: Vec<usize> = vec![source_pos];

        for row in self.grid.iter_mut() {
            // Get positions of all the beams.
            // Save for next iteration.
            // Get positions for all the splitters in current iteration.

            let none = get_object_positions(&row, Object::None);
            for n in none {
                if beams.contains(&n) { row[n] = Object::Beam };
            }

            let splitters = get_object_positions(&row, Object::Splitter);

            for splitter in splitters {

                if beams.contains(&splitter){
                    row[splitter+1] = Object::Beam;
                    row[splitter-1] = Object::Beam;

                    split_counter += 1;
                }

            }



            beams = get_object_positions(&row, Object::Beam);

        }

        split_counter
    }
}


fn get_object_positions(objects: &Vec<Object>, target_object: Object) -> Vec<usize> {

    let mut positions: Vec<usize> = vec![];

    objects.iter().enumerate().for_each(|(i,o)| if o == &target_object { positions.push(i) });

    positions
}

pub fn main(input: String) {

    let data = input;
    let data = TEST_DATA;

    let mut manifold: Manifold = Manifold::from_string(data.to_owned());

    let splits: usize = manifold.simulate_and_count_splits();

    println!("{}\n{}", manifold, splits);
}
