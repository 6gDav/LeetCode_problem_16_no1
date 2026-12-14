#[cfg(test)]
mod tests {
    use crate::solution::Solution as sol;

    #[test]
    fn three_sum_closest_exp1() {
        assert_eq!(sol::three_sum_closest(vec![-1,2,1,-4], 1), 2);
    }

    #[test]
    fn three_sum_closest_exp2() {
        assert_eq!(sol::three_sum_closest(vec![0,0,0], 1), 0);
    }
}