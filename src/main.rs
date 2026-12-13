mod solution;
use std::{println, vec};

use solution::Solution as sol;

fn main() {
    let nums: Vec<i32> = vec![-1, 2, 1, -4];
    let target: i32 = 1;
    let res: i32 = sol::three_sum_closest(nums, target);
    println!("{}", res)
}
