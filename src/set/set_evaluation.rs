use std::collections::HashSet;

pub fn eval_set(formula: &str, sets: Vec<Vec<i32>>) -> Vec<i32> {
    let universe: HashSet<i32> = sets.iter().flatten().copied().collect();
    let sets: Vec<HashSet<i32>> = sets.into_iter().map(|s| s.into_iter().collect()).collect();
    let mut stack: Vec<HashSet<i32>> = Vec::new();

    for c in formula.chars() {
        match c {
            'A'..='Z' => {
                let idx = (c as u8 - b'A') as usize;
                let set = sets
                    .get(idx)
                    .unwrap_or_else(|| {
                        panic!("eval_set: not enough sets provided for variable '{}'", c)
                    })
                    .clone();
                stack.push(set);
            }
            '!' => {
                let a = stack.pop().expect("eval_set: stack underflow on '!'");
                let complement: HashSet<i32> = universe.difference(&a).copied().collect();
                stack.push(complement);
            }
            '&' => {
                let b = stack.pop().expect("eval_set: stack underflow on '&'");
                let a = stack.pop().expect("eval_set: stack underflow on '&'");
                stack.push(a.intersection(&b).copied().collect());
            }
            '|' => {
                let b = stack.pop().expect("eval_set: stack underflow on '|'");
                let a = stack.pop().expect("eval_set: stack underflow on '|'");
                stack.push(a.union(&b).copied().collect());
            }
            '^' => {
                let b = stack.pop().expect("eval_set: stack underflow on '^'");
                let a = stack.pop().expect("eval_set: stack underflow on '^'");
                stack.push(a.symmetric_difference(&b).copied().collect());
            }
            '>' => {
                // A > B <=> !A | B
                let b = stack.pop().expect("eval_set: stack underflow on '>'");
                let a = stack.pop().expect("eval_set: stack underflow on '>'");
                let not_a: HashSet<i32> = universe.difference(&a).copied().collect();
                stack.push(not_a.union(&b).copied().collect());
            }
            '=' => {
                // A = B <=> (A & B) | (!A & !B)
                let b = stack.pop().expect("eval_set: stack underflow on '='");
                let a = stack.pop().expect("eval_set: stack underflow on '='");
                let not_a: HashSet<i32> = universe.difference(&a).copied().collect();
                let not_b: HashSet<i32> = universe.difference(&b).copied().collect();
                let left: HashSet<i32> = a.intersection(&b).copied().collect();
                let right: HashSet<i32> = not_a.intersection(&not_b).copied().collect();
                stack.push(left.union(&right).copied().collect());
            }
            _ => panic!("eval_set: invalid character '{}'", c),
        }
    }

    if stack.len() != 1 {
        panic!(
            "eval_set: final stack has {} element(s) instead of 1",
            stack.len()
        );
    }
    stack.pop().unwrap().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<i32>) -> Vec<i32> {
        v.sort();
        v
    }

    #[test]
    fn basic() {
        assert_eq!(sorted(eval_set("A", vec![vec![0, 1, 2]])), vec![0, 1, 2]);
        assert_eq!(sorted(eval_set("A!", vec![vec![0, 1, 2]])), vec![]);
        assert_eq!(
            sorted(eval_set("AB&", vec![vec![0, 1, 2], vec![0, 3, 4]])),
            vec![0]
        );
        assert_eq!(
            sorted(eval_set("AB|", vec![vec![0, 1, 2], vec![3, 4, 5]])),
            vec![0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn complex() {
        assert_eq!(
            sorted(eval_set("AB&!", vec![vec![0, 1, 2], vec![0, 3, 4]])),
            vec![1, 2, 3, 4]
        );
        assert_eq!(
            sorted(eval_set("AB|!", vec![vec![0, 1, 2], vec![0, 3, 4]])),
            vec![]
        );
        assert_eq!(
            sorted(eval_set("AB^", vec![vec![0, 1, 2], vec![0, 3, 4]])),
            vec![1, 2, 3, 4]
        );
        assert_eq!(
            sorted(eval_set("AB=", vec![vec![0, 1, 2], vec![0, 3, 4]])),
            vec![0]
        );
    }

    #[test]
    fn empty_sets() {
        assert_eq!(eval_set("A", vec![vec![]]), Vec::<i32>::new());
        assert_eq!(eval_set("A!", vec![vec![]]), Vec::<i32>::new());
        assert_eq!(sorted(eval_set("AB|", vec![vec![], vec![1]])), vec![1]);
    }

    #[test]
    #[should_panic(expected = "final stack")]
    fn empty_formula() {
        eval_set("", vec![vec![]]);
    }

    #[test]
    #[should_panic(expected = "stack underflow")]
    fn missing_operand() {
        eval_set("A&", vec![vec![]]);
    }

    #[test]
    #[should_panic(expected = "final stack")]
    fn leftover_values() {
        eval_set("AA", vec![vec![]]);
    }

    #[test]
    #[should_panic(expected = "invalid character")]
    fn invalid_character() {
        eval_set("?", vec![vec![]]);
    }

    #[test]
    #[should_panic(expected = "not enough sets")]
    fn missing_set() {
        eval_set("AB&", vec![vec![1]]);
    }
}
