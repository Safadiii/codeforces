use std::io::{self, Read};
use std::collections::HashMap;

pub fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let n: usize = iter.next().unwrap().parse().unwrap();

        let mut map: HashMap<usize, usize> = HashMap::new();

        let mut perm: Vec<usize> = iter.by_ref().take(n).enumerate().map(
            |(i, u)| {
                let u_parsed = u.parse::<usize>().unwrap();
                map.insert(u_parsed, i+1);
                u_parsed
        }).collect();

        perm.sort_by(|a, b| b.cmp(a));

        let mut curr_index = 1;
        let mut total_steps = 0;

        for b_box in perm {
            total_steps += map.get(&b_box).unwrap().abs_diff(curr_index);
            curr_index = *map.get(&b_box).unwrap();
        }

        println!("{}", total_steps);
    }
}