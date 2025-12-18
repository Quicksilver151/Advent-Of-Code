#![allow(unused)]

static TEST_DATA: &'static str =
"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";


struct Dial {
    value: i32,
}
impl Dial {
    fn rotate(&mut self, action: DialAction) -> i32 {

        let mut resets: i32 = 0;

        match action {
            DialAction::Left(a) => {
                for i in 0..a {
                    self.value -= 1;
                    if self.value == -1 {
                        self.value = 99;
                        // resets += 1;
                    } else if self.value == 0 {
                        resets += 1;
                    }

                }
            },

            DialAction::Right(a) => {
                for i in 0..a {
                    self.value += 1;
                    if self.value == 100 {
                        self.value = 0;
                        resets += 1;
                    }
                }
            },
        };

        resets
    }
}

enum DialAction {
    Left(i32),
    Right(i32),
}

fn parse_dial(dial: &str) -> DialAction {
    // strip char 0
    let char = dial.chars().nth(0).unwrap();
    let value = dial[1..].parse::<i32>().unwrap();
    match char {
        'L' => DialAction::Left(value),
        'R' => DialAction::Right(value),
        _ => panic!("Invalid dial"),
    }
}

pub fn main(input: String) {

    let start: i32 = 50;

    let mut dial = Dial{value: start};
    let mut counter: i32 = 0;

    let data = String::from(input);
    // let data = String::from(TEST_DATA);


    // for line in data
    let data_lines = data.lines().collect::<Vec<&str>>();

    for line in data_lines {
        let dial_action = parse_dial(line);
        counter += dial.rotate(dial_action);


        // dbg!(dial.value);
    }

    // left or right

    dbg!(&counter);

}
