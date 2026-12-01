use std::{cmp::max, collections::{HashSet, hash_map, hash_set}, iter::zip};

static TEST_DATA: &'static str =
"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

struct ID {
    value: u8,
    amount: u8,
}

pub fn main(input: String) {

    let data = input;
    // let data = TEST_DATA;

    let data: Vec<usize> = data
        .split("\n")
        .map(str::parse).flatten()
        .collect();

    let unique_values: Vec<usize> = data.clone()
        .into_iter().collect::<HashSet<usize>>()
        .into_iter().collect::<Vec<usize>>();

    let frequencies: Vec<usize> = unique_values.iter()
        .map(|x| { data.iter().filter(|y| y == &x).count() }).collect();


    let mut zipped: Vec<(usize, usize)> = unique_values.into_iter().zip(frequencies).collect();
    zipped.sort_by(|(_,f1), (_,f2)| f2.cmp(f1));
    zipped.reverse();

    let result = zipped[0].0 * zipped[1].0 * zipped[2].0;


    dbg!(result);

}
