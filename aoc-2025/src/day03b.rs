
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

    let mut largest_list: Vec<u128> = vec![];

    for line in data {

        let mut chars: Vec<u128> = line.chars().map(|x| x.to_digit(10).unwrap().try_into().unwrap()).collect::<Vec<u128>>();
        let mut largest: u128 = 0;

        // god will never forgive me

        for i in 0..chars.len() {
            let first_char = chars[i];
            let remaining_chars = chars[i+1..].to_vec();

            for j in 0..remaining_chars.len() {
                let second_char = remaining_chars[j]; 
                let remaining_chars = remaining_chars[j+1..].to_vec();

                for k in 0..remaining_chars.len() {
                    let third_char = remaining_chars[k];
                    let remaining_chars = remaining_chars[k+1..].to_vec();

                    for l in 0..remaining_chars.len() {
                        let fourth_char = remaining_chars[l];
                        let remaining_chars = remaining_chars[l+1..].to_vec();

                        for m in 0..remaining_chars.len() {
                            let fifth_char = remaining_chars[m];
                            let remaining_chars = remaining_chars[m+1..].to_vec();

                            for n in 0..remaining_chars.len() {
                                let sixth_char = remaining_chars[n];
                                let remaining_chars = remaining_chars[n+1..].to_vec();

                                for o in 0..remaining_chars.len() {
                                    let seventh_char = remaining_chars[o];
                                    let remaining_chars = remaining_chars[o+1..].to_vec();

                                    for p in 0..remaining_chars.len() {
                                        let eighth_char = remaining_chars[p];
                                        let remaining_chars = remaining_chars[p+1..].to_vec();

                                        for q in 0..remaining_chars.len() {
                                            let ninth_char = remaining_chars[q];
                                            let remaining_chars = remaining_chars[q+1..].to_vec();

                                            for r in 0..remaining_chars.len() {
                                                let tenth_char = remaining_chars[r];
                                                let remaining_chars = remaining_chars[r+1..].to_vec();

                                                for s in 0..remaining_chars.len() {
                                                    let eleventh_char = remaining_chars[s];
                                                    let remaining_chars = remaining_chars[s+1..].to_vec();

                                                    for t in 0..remaining_chars.len() {
                                                        let twelfth_char = remaining_chars[t];

                                                        let comb = first_char * 100000000000
                                                        + second_char         * 10000000000
                                                        + third_char          * 1000000000
                                                        + fourth_char         * 100000000
                                                        + fifth_char          * 10000000
                                                        + sixth_char          * 1000000
                                                        + seventh_char        * 100000
                                                        + eighth_char         * 10000
                                                        + ninth_char          * 1000
                                                        + tenth_char          * 100
                                                        + eleventh_char       * 10
                                                        + twelfth_char        * 1;


                                                        if comb > largest {
                                                            largest = comb;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        dbg!(&largest);

        largest_list.push(largest);
    }

    let sum = largest_list.iter().sum::<u128>();
    println!("{sum}");
}
