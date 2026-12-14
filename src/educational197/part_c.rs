use std::hash::Hash;
use std::io::{self, Read};
use std::collections::{HashMap, HashSet};

pub fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();
    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let n: usize = iter.next().unwrap().parse().unwrap(); // length of array
        let mut maps: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut arr= Vec::with_capacity(n);
        let mut ans = 0;

        for i in 0..n {
            let number: usize = iter.next().unwrap().parse().unwrap();
            maps.entry(number)
                .and_modify(|vec| vec.push(i))
                .or_insert_with(|| vec![i]);  
            arr.push(number);      
        }

        for indices in maps.values() {
            for pair in indices.windows(2) {
                let i = pair[0];
                let j = pair[1];

                let is_unique = maps.values().all(|positions| {
                    positions.iter()
                        .filter(|&&p| p > i && p < j)
                        .take(2)
                        .count() < 2
                });

                if is_unique {
                    ans += 1;
                }
            }
        }


        println!("{:?}", ans);
    }   
}