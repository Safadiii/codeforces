use std::io::{self, Read};

pub fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let n: usize = iter.next().unwrap().parse().unwrap();

        let mut min_key: i32 = -1;
        //wbwwbwwbwwbw soo iif counter is 1,4,7,10

        for _ in 0..n {
            let key_n: i32 = iter.next().unwrap().parse().unwrap();

            if key_n % 3 == 2 {
                continue;
            } else {
                if key_n < min_key || min_key == -1 {
                    min_key = key_n
                }
            }
        }
        println!("{}", min_key);

    }

}