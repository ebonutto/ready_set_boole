use super::boole::{collect_variables, substitute};
use super::boolean_evaluation::eval_formula;

pub fn sat(formula: &str) -> bool {
    let mut variables = collect_variables(formula);

    if variables.is_empty() {
        return eval_formula(formula);
    }

    let n = variables.len();

    for mask in 0..(1usize << n) {
        if eval_formula(&substitute(formula, &variables, mask)) {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subject() {
        assert_eq!(sat("AB|"), true);
        assert_eq!(sat("AB&"), true);
        assert_eq!(sat("AA!&"), false);
        assert_eq!(sat("AA^"), false);
    }
}
