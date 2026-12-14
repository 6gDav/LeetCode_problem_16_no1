# <a href="https://leetcode.com/problems/3sum-closest/description/">16. 3Sum Closest
</a>

## 📝 Description

You are given an integer array nums of length n and an integer target.

Find three integers at distinct indices in nums such that the sum is closest to target.

Return the sum of the three integers.

You may assume that each input would have exactly one solution.

## 🧠 How I solved the problem 

I started by sorting the numbers to make searching easier. After this, I implemented a for loop to iterate through the list by index, and inside it, a nested while loop using two pointers moving from both ends (left to right and right to left) toward the middle. To find the closest sum to the *target*, I add the three numbers together and check the absolute difference between this sum and the *target*. If this distance is smaller than our previous best result, I update the best value. Then, I move the left or right pointer inward depending on whether the sum is smaller or larger than the *target*.

## ➗ Complexity

* **Time complexity**: *O(n^2)* - I used twoo loops.
* **Space complexity**: *O(n1)* - No additional data structures are created.

## 📊 Benchmark

I made it in release mode for more accurate results:
```bash
cargo run --release
```

Hardware: *Apple Mac Mini M4*

### 🤏 Small Input Test

* **Execution Time**: *917ns*
* **Memory Delta**: *0 bytes*
* **Current Memory**: *1540096 bytes*

### 😖 Stress Test (Large Input)

* **Execution Time**: *1.173625ms*
* **Memory Delta**: *0 bytes*
* **Current Memory**: *1556480 bytes*

## ❗️LeetCode dont't accept this solution ❗️