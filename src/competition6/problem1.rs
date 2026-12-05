use core::num;
use std::io::{self, Read};

pub fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let _len: usize = iter.next().unwrap().parse().unwrap();
        let s: String = iter.next().unwrap().parse().unwrap();

        let mut vec: Vec<char> = s.chars().collect();


        if vec.len() > 1 {
            let mut i = vec.len() - 2;

            loop {
                if i + 1 < vec.len() && vec[i] != vec[i + 1] {
                    vec.remove(i + 1);
                } else {
                    if i == 0 {
                        break;
                    }
                    i -= 1;
                }

            }
        }


        println!("{}", vec.len());
    }
}