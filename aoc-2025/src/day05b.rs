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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    fn get_id_count(&self) -> usize {
        self.top + 1 - self.bot
    }

    fn is_overlapping(&self, range: &Range) -> bool {
        // is this range overlapping the other range
        if range.contains_id(self.top) {
            return true;
        }
        if range.contains_id(self.bot) {
            return true;
        }
        return false;
    }

    fn combine_overlapping_range(&mut self, range: Range) {
        if range.contains_id(self.top) {
            self.top = range.top;
        }
        if range.contains_id(self.bot) {
            self.bot = range.bot;
        }
    }
}

trait Unique<T> {
    fn push_unique(&mut self, range: T);
}

impl Unique<Range> for Vec<Range> {
    fn push_unique(&mut self, range: Range) {
        if self.contains(&range) { return };
        self.push(range);
    }
}

trait Poppy<T> {
    fn pop_back(&mut self) -> Option<T>;
}
impl Poppy<Range> for Vec<Range> {
    fn pop_back(&mut self) -> Option<Range> {
        self.reverse();
        let pop = self.pop();
        self.reverse();
        pop
    }
}


pub fn main(input: String) {

    let data = &input.trim();
    // let data = TEST_DATA;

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
    let mut combined_ranges: Vec<Range> = vec![];


    let mut loops = 0;
    loop {

        let mut overlaps: usize = 0;

        let mut cmp_range = ranges.pop_back().unwrap();

        for range in ranges.clone() {
            if cmp_range.is_overlapping(&range) {
                overlaps += 1;
                cmp_range.combine_overlapping_range(range)
            }
        }

        ranges.push_unique(cmp_range);


        // dbg!(&ranges, overlaps);

        loops += 1;
        if overlaps == 0 && loops >= 10000 /* brute-force number of loops lmao */ { break };
    }

    counter = ranges.iter()
        .map(|r| r.get_id_count())
        .sum();


    println!("{counter}")
}
