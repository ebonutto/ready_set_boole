pub fn powerset(set: Vec<i32>) -> Vec<Vec<i32>> {
    let n = set.len();
    assert!(
        n < usize::BITS as usize,
        "powerset: set too large, would overflow (max {} elements)",
        usize::BITS - 1
    );

    let size = 1usize << n;
    let mut result: Vec<Vec<i32>> = Vec::with_capacity(size);

    for mask in 0..size {
        let mut subset: Vec<i32> = Vec::with_capacity(mask.count_ones() as usize);

        let mut m = mask;
        while m != 0 {
            let i = m.trailing_zeros() as usize;
            subset.push(set[i]);
            m &= m - 1;
        }

        result.push(subset);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        assert_eq!(powerset(vec![1]), vec![vec![], vec![1]]);
        assert_eq!(
            powerset(vec![1, 2]),
            vec![vec![], vec![1], vec![2], vec![1, 2]]
        );
        assert_eq!(
            powerset(vec![1, 2, 3]),
            vec![
                vec![],
                vec![1],
                vec![2],
                vec![1, 2],
                vec![3],
                vec![1, 3],
                vec![2, 3],
                vec![1, 2, 3]
            ]
        );
    }

    #[test]
    fn empty() {
        assert_eq!(powerset(vec![]), vec![vec![]]);
    }

    #[test]
    #[should_panic(expected = "set too large")]
    fn set_too_large() {
        powerset((0..usize::BITS as i32).collect());
    }
}
