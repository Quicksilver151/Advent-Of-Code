
static TEST_DATA: &'static str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

// for each number in range:
// get the number of characters in the number
// n where, from 1 to half the number of characters:
// loop through n number of characters to check if they repeat

fn sum_strings(input: &[String]) -> String {
    let mut result: String = "".to_string();
    for i in 0..input.len() {
        result = result + &input[i];
    }
    return result;
}

pub fn main(input: String) {

    let data = input;
    // let data = TEST_DATA;

    let data = data.trim();
    let data = data.split(",");

    let mut values: Vec<i64> = vec![];

    for range in data {
        let range: Vec<i64> = range.split("-").map(|x| x.parse().unwrap()).collect();

        for i in range[0]..range[1]+1 {
            let number = i.to_string();

            let number_len = number.len();

            // get all the numbers number_len is divisible by
            let mut dividers: Vec<usize> = vec![];
            for i in 1..number_len+1 {
                if number_len % i == 0 {
                    dividers.push(i);
                }
            }
            for divider in dividers {
                let mut splits: Vec<String> = number.chars().map(|x|x.to_string()).collect();
                splits = splits.chunks(divider).map(sum_strings).collect();
                if splits.len() == 1 {
                    continue;
                }
                if splits.iter().all(|x| { x == &splits[0]}) {
                    // dbg!(i);
                    values.push(i);
                }
            }
            // dbg!(number);
            // dbg!(dividers);

        }
    }

    values.dedup();
    // dbg!(&values);
    println!("{}", values.iter().sum::<i64>());
}
