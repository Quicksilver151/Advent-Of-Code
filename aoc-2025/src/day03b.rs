
static TEST_DATA: &'static str =
"987654321111111
811111111111119
234234234234278
818181911112111";



// i give up. gpt this sht
fn max_subsequence(vec: &mut Vec<usize>, size: usize) -> Vec<usize> {
    let mut stack: Vec<usize> = Vec::with_capacity(vec.len());
    let mut removals = vec.len().saturating_sub(size);

    for &d in vec.iter() {
        while removals > 0
            && !stack.is_empty()
            && *stack.last().unwrap() < d
        {
            stack.pop();
            removals -= 1;
        }
        stack.push(d);
    }

    stack.truncate(size);
    stack
}

fn remove_lowest_priority_number(vec: &mut Vec<usize>) {
    let mut priority_list: Vec<usize> = vec![];
    for (i, char) in vec.iter().enumerate() {
        let priority = (vec.len() - i);
        let power:usize = 10;
        let priority = power.pow(priority.try_into().unwrap());

        priority_list.push(char * priority);
    }
    println!("{priority_list:?}");
    let lowest = priority_list.iter().min().unwrap();
    let lowest_position = priority_list.iter().position(|x| x == lowest).unwrap();
    vec.remove(lowest_position);
}



pub fn main(input: String) {

    let data = input.trim();
    // let data = TEST_DATA;

    let data = data.split("\n").collect::<Vec<&str>>();

    let mut largest_list: Vec<usize> = vec![];

    for line in data {

        let mut chars: Vec<usize> = line.chars().map(|x| x.to_digit(10).unwrap().try_into().unwrap()).collect::<Vec<usize>>();
        let mut largest: usize = 0;


        // println!("{chars:?}");
        chars = max_subsequence(&mut chars, 12);
        // println!("{chars:?}");

        largest = chars.iter().map(|x| x.to_string()).collect::<Vec<String>>().join("").parse().unwrap();

        largest_list.push(largest);
    }

    let sum = largest_list.iter().sum::<usize>();
    println!("{sum}");
}
