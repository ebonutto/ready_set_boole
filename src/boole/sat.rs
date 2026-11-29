use super::boole::{collect_variables, substitute};
use super::boolean_evaluation::eval_formula;

pub fn sat(formula: &str) -> bool {
    let variables = collect_variables(formula);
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
    fn basic() {
        assert_eq!(sat("AB&"), true);
        assert_eq!(sat("AB|"), true);
        assert_eq!(sat("AA!&"), false);
        assert_eq!(sat("AA!|"), true);
        assert_eq!(sat("AA^"), false);
    }

    #[test]
    fn no_variable() {
        assert_eq!(sat("1"), true);
        assert_eq!(sat("0"), false);
        assert_eq!(sat("11&"), true);
        assert_eq!(sat("10&"), false);
    }

    #[test]
    fn complex() {
        assert_eq!(sat("AA!|!"), false);
        assert_eq!(sat("AB&A!&"), false);
    }
}
