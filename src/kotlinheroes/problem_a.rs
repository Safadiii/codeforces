use std::io::{self, Read};

pub fn main() {

    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let hours: u32 = iter.next().unwrap().parse().unwrap();
        let minutes: u32 = iter.next().unwrap().parse().unwrap();

        let total_minutes = 1440;

        println!("{}", total_minutes - (hours*60 + minutes));
    }
}