use std::fmt;

static TEST_DATA: &'static str =
"3-5
10-14
16-20
12-18

1
5
8
11
17
32";

// create a range. check if number in range. repeat for all ranges. count 1 if present in any range

#[derive(Debug)]
struct Range {
    bot: usize,
    top: usize,
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.bot, self.top)
    }
}

impl Range {
    fn from_string(string: &str) -> Range {
        let string = string.trim();
        let (bot, top) = match string.split_once("-") {
            Some(split) => split,
            None => {("","")}
        };
        let bot: usize = bot.parse().unwrap();
        let top: usize = top.parse().unwrap();

        Range { bot, top }
    }

    fn contains_id(&self, id: usize) -> bool {
        !(id > self.top || id < self.bot)
    }

    fn get_as_list(&self) -> Vec<usize> {
        (self.bot..(self.top+1)).collect()
    }
}

fn combine_overlapping_lists(list1: &mut Vec<usize>, list2: Vec<usize>) {
    for number in list2 {
        if list1.contains(&number) { continue };
        list1.push(number);
    }
}


pub fn main(input: String) {

    let data = &input.trim();
    let data = TEST_DATA;

    let (range_text, id_text) = data.split_once("\n\n").unwrap();

    // parsing
    let mut ranges: Vec<Range> = vec![];
    for line in range_text.split("\n") {
        let range = Range::from_string(line);
        ranges.push(range);
    }

    let mut ids: Vec<usize> = vec![];
    for line in id_text.split("\n") {
        let id: usize = line.parse().unwrap();
        ids.push(id);
    }

    // processing
    let mut counter: usize = 0;
    let mut cumulative_list: Vec<usize> = vec![];

    for range in ranges {
        let list: Vec<usize> = range.get_as_list();
        dbg!(&list);
        combine_overlapping_lists(&mut cumulative_list, list);
    }
    
    counter = cumulative_list.len();


    println!("{counter}")
}

