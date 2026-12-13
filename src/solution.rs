use std;

pub struct Solution;

impl Solution {
    pub fn three_sum_closest(mut nums: Vec<i32>, target: i32) -> i32 {
        nums.sort();

        let mut best: i32 = nums[0] + nums[1] + nums[2];

        for i in 0..nums.len() {
            let mut left_iter: usize = i + 1;
            let mut right_iter: usize = nums.len() - 1;

            while left_iter < right_iter {
                let mut sum = nums[i] + nums[left_iter] + nums[right_iter];

                if (sum - target).abs() < (best - target).abs() {
                    best = sum;
                }
                if sum < target {
                    left_iter += 1; 
                } else if sum > target {
                    right_iter -= 1; 
                } else {
                    return sum; 
                }
            }
        }

        best
    }
}
