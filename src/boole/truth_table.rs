use super::boole::{collect_variables, substitute};
use super::boolean_evaluation::eval_formula;

fn print_header(variables: &[char]) {
    for v in variables {
        print!("| {} ", v);
    }
    println!("| = |");
}

fn print_separator_line(n: usize) {
    for _ in 0..=n {
        print!("|---");
    }
    println!("|");
}

fn print_row(n: usize, mask: usize, result: bool) {
    for pos in 0..n {
        let bit = (mask >> (n - 1 - pos)) & 1;
        print!("| {} ", bit);
    }
    println!("| {} |", if result { 1 } else { 0 });
}

pub fn print_truth_table(formula: &str) {
    let variables = collect_variables(formula);

    if variables.is_empty() {
        panic!("print_truth_table: no variable found");
    }

    let n = variables.len();

    print_header(&variables);
    print_separator_line(n);

    for mask in 0..(1usize << n) {
        let result = eval_formula(&substitute(formula, &variables, mask));
        print_row(n, mask, result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "no variable found")]
    fn empty() {
        print_truth_table("");
    }
}
