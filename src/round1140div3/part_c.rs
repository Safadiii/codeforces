use core::num;
use std::io::{self, Read};


pub fn main() {

    let mut input = String::new();

    io::stdin().read_to_string(&mut input);

    let mut iter = input.split_whitespace();

    let t: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let n: usize = iter.next().unwrap().parse().unwrap();
        let x: u128 = iter.next().unwrap().parse().unwrap();

        let mut curr_number: u128 = iter.next().unwrap().parse().unwrap();
        let mut final_output: String = String::from("-");
        let mut possible = true;

        for _ in 0..n-1 {
            let number: u128 = iter.next().unwrap().parse().unwrap();
            if number >= curr_number {
                final_output.push('-');
                curr_number = number;
            } else {
                if number + x < curr_number && number * x < curr_number {
                    possible = false;
                }
                let number_pls = number + x;
                let number_mult = number * x;

                if number_mult >= curr_number && (number_pls < curr_number || number_mult <= number_pls) {
                    final_output.push('*');
                    curr_number = number_mult;
                } else {
                    final_output.push('+');
                    curr_number = number_pls;
                }
            }
        }
        if possible {
            println!("{}", final_output);   
        } else {
            println!("-1");
        }
    }
}