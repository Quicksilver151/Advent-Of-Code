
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

#[derive(Debug)]
struct Beams {
    positions: Vec<usize>,
    strength: Vec<usize>,

}

impl Beams {
    fn sum(self) -> usize {
        self.strength.iter().sum()
    }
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
struct QTManifold {
    grid: Vec<Vec<Object>>
}

impl std::fmt::Display for QTManifold {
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

impl QTManifold {
    fn from_string(string: String) -> QTManifold {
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

        QTManifold { grid }
    }


    fn simulate_and_count_splits(&mut self) -> Beams {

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

        let mut beams: Beams = Beams { positions: vec![source_pos], strength: vec![1] } ;

        for row in self.grid.iter_mut() {


            // just for drawing. not persistent
            let none = get_object_positions(&row, Object::None);
            for n in none {
                if beams.positions.contains(&n) { row[n] = Object::Beam };
            }

            let splitters = get_object_positions(&row, Object::Splitter);

            for splitter in splitters {

                if beams.positions.contains(&splitter){

                    // if a beam goes to empty slot, new beam with strength 1
                    // if a beam goes to a slot with a beam, sum both beam strengths

                    let beam_positions: Vec<usize> = get_object_positions(&beams.positions, splitter);

                    beams.positions = beams.positions.into_iter()
                        .enumerate()
                        .filter(|(i, x)| !beam_positions.contains(i))
                        .map(|(i,x)| x)
                        .collect();


                    beams.positions.push(splitter+1);
                    beams.strength.push(1);
                    beams.positions.push(splitter-1);
                    beams.strength.push(1);

                    // println!("{beams:?}")

                    // row[splitter+1] = Object::Beam;
                    // row[splitter-1] = Object::Beam;

                    // split_counter += 2;

                    // if beams.positions.contains(splitters+1) {
                    //     beams.positions[splitters+1] += beams.po
                    // }
                    // beams.positions.push(value);
                }

            }



            // beams = get_object_positions(&row, Object::Beam);

        }

        beams
    }
}


fn get_object_positions<T>(objects: &Vec<T>, target_object: T) -> Vec<usize> where T: PartialEq{

    let mut positions: Vec<usize> = vec![];

    objects.iter().enumerate().for_each(|(i,o)| if o == &target_object { positions.push(i) });

    positions
}

pub fn main(input: String) {

    let data = input;
    let data = TEST_DATA;

    let mut manifold: QTManifold = QTManifold::from_string(data.to_owned());

    let splits: usize = manifold.simulate_and_count_splits().sum();

    println!("{}\n{}", manifold, splits);
}
