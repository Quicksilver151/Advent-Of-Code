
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

pub fn main(input: String) {

    let data = input;
    // let data = TEST_DATA;

    let mut data: Vec<&str> = data.trim().split("\n").collect();

    let mut sets: Vec<Set> = vec![];

    let last_col: Vec<&str> = data.pop().unwrap().split_whitespace().collect();
    for operation in last_col {
        match operation {
            "*" => sets.push(Set{numbers: vec![], operation: Op::Mul}),
            "+" => sets.push(Set{numbers: vec![], operation: Op::Add}),
            _ => todo!("do nothing"),
        }
    }

    for line in data {
        for (i, column) in line.split_whitespace().enumerate() {
            sets[i].numbers.push(column.parse::<usize>().unwrap());
        }
    }

    let sum: usize = sets.into_iter().map(|n| n.operate()).sum();

    println!("{:?}", sum);
}
