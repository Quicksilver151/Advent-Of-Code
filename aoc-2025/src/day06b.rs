use std::str::Chars;


static TEST_DATA: &'static str =
"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";

#[derive(Debug)]
enum Op {
    Add,
    Mul,
}

#[derive(Debug)]
struct Set {
    numbers: Vec<usize>,
    operation: Op
}

impl Set {
    fn operate(mut self) -> usize {
        let mut total: usize = self.numbers.pop().unwrap();

        for number in self.numbers {
            match self.operation {
                Op::Add => total += number,
                Op::Mul => total *= number,
            }
        }

        total
    }
}

// i need a new way to parse this
// read the file:
// xxx
// xxx
// xxx
// in the order
// 630
// 741
// 852
//
// get length across: count till newline
// get length down: count total newlines
//
// iterate over each len(x) and height(y)
//
// char process order (Coords):
// 2, 0
// 2, 1
// 2, 2
//
// 1, 0
// 1, 1
// 1, 2
//
// 0, 0
// 0, 1
// 0, 2

fn reorder_input(string: String) -> String {
    let mut chars: Vec<char> = vec![];
    let line_count = string.chars().filter(|c| c == &'\n').count()+1;
    let line_width = string.chars().position(|c| c == '\n').unwrap();

    let char_grid:Vec<Vec<char>> = string.split('\n').map(|line| line.chars().collect()).collect();

    for x in 0..line_width {
        let x = line_width - x - 1;

        for y in 0..line_count {
            if y == line_count-1{
                chars.push(' ');
            }
            chars.push(char_grid[y][x]);
        }
    }

    chars.into_iter().collect()
}

pub fn main(input: String) {

    let data = input.trim_matches('\n');
    // let data = TEST_DATA;

    let data = reorder_input(data.to_owned());

    // finally data arranged in a sane way
    let data: Vec<&str> = data.split_whitespace().collect();

    let mut sets: Vec<Set> = vec![];
    let mut numbers: Vec<usize> = vec![];

    for value in data.into_iter() {
        let is_numeric = value.parse::<usize>().is_ok();
        match value {
            "*" => {
                sets.push(Set{numbers, operation: Op::Mul});
                numbers = vec![];
            },
            "+" => {
                sets.push(Set{numbers, operation: Op::Add});
                numbers = vec![];
            },
            number => numbers.push(number.parse::<usize>().unwrap()),
        }
    }

    let sum: usize = sets.into_iter().map(|n| n.operate()).sum();

    println!("{:?}", sum);
}
