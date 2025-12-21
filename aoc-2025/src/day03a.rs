
static TEST_DATA: &'static str =
"987654321111111
811111111111119
234234234234278
818181911112111";

// for each line
// for each number, select a number that comes after that produces the largest number

pub fn main(input: String) {

    let data = input;
    // let data = TEST_DATA;

    let data = data.split("\n").collect::<Vec<&str>>();

    let mut largest_list: Vec<u32> = vec![];

    for line in data {

        let mut chars: Vec<u32> = line.chars().map(|x| x.to_digit(10).unwrap()).collect::<Vec<u32>>();
        let mut largest: u32 = 0;

        for i in 0..chars.len() {
            let first_char = chars[i];
            let remaining_chars = chars[i+1..].to_vec();

            for j in 0..remaining_chars.len() {
                let second_char = remaining_chars[j]; 

                let comb: u32 = first_char * 10 + second_char;

                if comb > largest {
                    largest = comb;
                }
            }
        }

        largest_list.push(largest);
    }

    let sum = largest_list.iter().sum::<u32>();
    println!("{sum}");
}
