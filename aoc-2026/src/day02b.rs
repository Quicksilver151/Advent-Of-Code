use std::{char, io::SeekFrom::Current, iter, path::Iter, string, sync::WaitTimeoutResult};


static TEST_DATA: &'static str =
"bbvb";

#[derive(Debug, Clone, Copy, Ord, PartialEq, Eq, PartialOrd)]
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

fn sort_waypoints(data: Vec<Waypoint>) -> Vec<Waypoint> {
    // count all for each color
    // add n number of red
    // add n number of violet, green, yellow, orange, backwards in order
    let mut r: usize = 0;
    let mut o: usize = 0;
    let mut y: usize = 0;
    let mut g: usize = 0;
    let mut b: usize = 0;
    let mut v: usize = 0;

    for waypoint in data {
        match waypoint {
            Waypoint::Red    => r += 1,
            Waypoint::Orange => o += 1,
            Waypoint::Yellow => y += 1,
            Waypoint::Green  => g += 1,
            Waypoint::Blue   => b += 1,
            Waypoint::Violet => v += 1,
        };
    };

    let mut data: Vec<Waypoint> = vec![];

    data.extend(iter::repeat_n(Waypoint::Red,    r));
    data.extend(iter::repeat_n(Waypoint::Violet, v));
    data.extend(iter::repeat_n(Waypoint::Blue,   b));
    data.extend(iter::repeat_n(Waypoint::Green,  g));
    data.extend(iter::repeat_n(Waypoint::Yellow, y));
    data.extend(iter::repeat_n(Waypoint::Orange, o));

    return data;
}


pub fn main(input: String) {

    let data: String = input.trim_end().into();
    // let data: String = "roygbvroygbvroygbv".into();

    let mut sum_distance: isize = 0;
    let mut distance: isize = 0;
    let mut data: Vec<Waypoint> = data.chars().into_iter().map(to_enum).collect();
    data =  sort_waypoints(data);
    let mut last_waypoint: Waypoint = Waypoint::Red; // to start at 0. no bearing on the start of the actual program

    for i in data {
        distance = last_waypoint.get_distance_to(i.clone());
        sum_distance += distance;

        last_waypoint = i;
    }

    println!("{}", sum_distance);
}
