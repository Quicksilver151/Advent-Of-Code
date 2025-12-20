
static TEST_DATA: &'static str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

// for each number in range:
// get the number of characters in the number
// n where, from 1 to half the number of characters:
// loop through n number of characters to check if they repeat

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

            let splits = number.split_at(number.len() / 2);

            if splits.0 == splits.1 {
                // values.push(i);
            }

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
                match divider {
                    1 => {},
                    2 => splits = splits.chunks(2).map(|x| x[0].to_string()+ &x[1].to_string()).collect(),
                    3 => splits = splits.chunks(3).map(|x| x[0].to_string()+ &x[1].to_string()+ &x[2].to_string()).collect(),
                    4 => splits = splits.chunks(4).map(|x| x[0].to_string()+ &x[1].to_string()+ &x[2].to_string()+ &x[3].to_string()).collect(),
                    5 => splits = splits.chunks(5).map(|x| x[0].to_string()+ &x[1].to_string()+ &x[2].to_string()+ &x[3].to_string()+ &x[4].to_string()).collect(),
                    6 => splits = splits.chunks(6).map(|x| x[0].to_string()+ &x[1].to_string()+ &x[2].to_string()+ &x[3].to_string()+ &x[4].to_string()+ &x[5].to_string()).collect(),
                    _ => continue
                }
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
