use std::{char, string};


static TEST_DATA: &'static str =
"bbvb";

#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn get_distance_to(self, target: Waypoint) -> isize {
        let current: isize = self as isize;
        let target: isize = target as isize; 
        // dbg!(&current);
        // dbg!(&target);

        if current >= target {
            target + 6 - current
        } else {
            target - current
        }
    }
}

fn to_enum(charachter: char) -> Waypoint {
    match charachter {
        'r' => Waypoint::Red,
        'o' => Waypoint::Orange,
        'y' => Waypoint::Yellow,
        'g' => Waypoint::Green,
        'b' => Waypoint::Blue,
        'v' => Waypoint::Violet,
        _ => todo!("why are there other letters?")
    }
}


pub fn main(input: String) {

    let data: String = input.trim_end().into(); //data doenst include first instruction

    let mut last_waypoint = Waypoint::Blue; //hardcoded first intruction

    let mut sum_distance: isize = 0;
    let mut distance = Waypoint::Red.get_distance_to(last_waypoint.clone());
    sum_distance += distance;

    for i in data.chars().into_iter().map(to_enum) {

        distance = last_waypoint.get_distance_to(i.clone());
        sum_distance += distance;

        last_waypoint = i;
    }

    println!("{}", sum_distance);
}
