
static TEST_DATA: &'static str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";


// for each comma separated value
// for each range given
// loop through the range. split each value in half. return value if both are equal. sum all the invalid ids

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
                values.push(i);
            }
        }
    }

    println!("{}", values.iter().sum::<i64>());
}
