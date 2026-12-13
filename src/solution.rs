use std::{print, todo};

pub struct Solution;

impl Solution {
    pub fn three_sum_closest(mut nums: Vec<i32>, target: i32) -> i32 {
        nums.sort();

        for i in 0..nums.len() {
            print!(" {}", i);

            let mut left_iter: usize = i + 1;
            let mut right_iter: usize = nums.len() - 1;

            while left_iter < right_iter {
                let mut sum = nums[i] + nums[left_iter] + nums[right_iter];

                left_iter += 1;
                right_iter -= 1;
            }
        }

        0
    }
}
