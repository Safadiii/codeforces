use std::io::{self, Read};

pub fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();
    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let n: usize = iter.next().unwrap().parse().unwrap();
        let s: Vec<char> = iter.next().unwrap().chars().collect();

        let mut ans = 0;
        let mut curr_c: char = s[0];
        let mut added = false;

        for i in 1..=n {
            if s[i] == curr_c && !added {
                ans += 1;
                added = true;
            } else if s[i] != curr_c {
                curr_c = s[i];
                added = false;
            }
        }

        println!("{}", ans);
    }
}