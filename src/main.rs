mod arithmetic;
mod boole;
mod encoding;
mod set;
mod space;

use arithmetic::adder::adder;
use arithmetic::multiplier::multiplier;

use encoding::gray_code::gray_code;

use boole::boolean_evaluation::eval_formula;
use boole::conjunctive_normal_form::conjunctive_normal_form;
use boole::negation_normal_form::negation_normal_form;
use boole::sat::sat;
use boole::truth_table::print_truth_table;

use set::powerset::powerset;
use set::set_evaluation::eval_set;

use space::curve::map;
use space::inverse_function::reverse_map;

fn title(text: &str) {
    println!("\n=== {} ===", text);
}

fn ex00_adder() {
    title("Exercise 00 - Adder");
    println!("adder(1, 0) = {} (expected 1)", adder(1, 0));
    println!("adder(1, 1) = {} (expected 2)", adder(1, 1));
    println!("adder(3, 4) = {} (expected 7)", adder(3, 4));
}

fn ex01_multiplier() {
    title("Exercise 01 - Multiplier");
    println!("multiplier(1, 0) = {} (expected 0)", multiplier(1, 0));
    println!("multiplier(1, 2) = {} (expected 2)", multiplier(1, 2));
    println!("multiplier(6, 7) = {} (expected 42)", multiplier(6, 7));
}

fn ex02_gray_code() {
    title("Exercise 02 - Gray code");
    println!("gray_code(0) = {} (expected 0)", gray_code(0));
    println!("gray_code(1) = {} (expected 1)", gray_code(1));
    println!("gray_code(2) = {} (expected 3)", gray_code(2));
    println!("gray_code(4) = {} (expected 6)", gray_code(4));
    println!("gray_code(5) = {} (expected 7)", gray_code(5));
    println!("gray_code(6) = {} (expected 5)", gray_code(6));
    println!("gray_code(7) = {} (expected 4)", gray_code(7));
    println!("gray_code(8) = {} (expected 12)", gray_code(8));
}

fn ex03_eval_formula() {
    title("Exercise 03 - Boolean evaluation");
    println!(
        "eval_formula(\"0\") = {} (expected false)",
        eval_formula("10&")
    );
    println!(
        "eval_formula(\"10|\") = {} (expected true)",
        eval_formula("10|")
    );
    println!(
        "eval_formula(\"10^\") = {} (expected true)",
        eval_formula("10^")
    );
    println!(
        "eval_formula(\"1011||=\") = {} (expected true)",
        eval_formula("1011||=")
    );
}

fn ex04_truth_table() {
    title("Exercise 04 - Truth table");
    println!("print_truth_table(\"AB&C|\")");
    print_truth_table("AB&C|");
}

fn ex05_nnf() {
    title("Exercise 05 - Negation Normal Form");
    println!(
        "negation_normal_form(\"AB&!\") = {} (expected A!B!|)",
        negation_normal_form("AB&!")
    );
    println!(
        "negation_normal_form(\"AB|!\") = {} (expected A!B!&)",
        negation_normal_form("AB|!")
    );
    println!(
        "negation_normal_form(\"AB>\") = {} (expected A!B|)",
        negation_normal_form("AB>")
    );
    println!(
        "negation_normal_form(\"AB=\") = {} (expected AB&A!B!&|)",
        negation_normal_form("AB=")
    );
}

fn ex06_cnf() {
    title("Exercise 06 - Conjunctive Normal Form");
    println!(
        "conjunctive_normal_form(\"AB|C&\") = {} (expected AB|C&)",
        conjunctive_normal_form("AB|C&")
    );
    println!(
        "conjunctive_normal_form(\"AB&C|\") = {} (expected AC|BC|&)",
        conjunctive_normal_form("AB&C|")
    );
    println!(
        "conjunctive_normal_form(\"AB^\") = {} (expected AA!|AB|&B!A!|B!B|&&)",
        conjunctive_normal_form("AB^")
    );
    println!(
        "conjunctive_normal_form(\"AB=\") = {} (expected AA!|AB!|&BA!|BB!|&&)",
        conjunctive_normal_form("AB=")
    );
}

fn ex07_sat() {
    title("Exercise 07 - SAT");
    println!("sat(\"AB&\") = {} (expected true)", sat("AB&"));
    println!("sat(\"AA!&\") = {} (expected false)", sat("AA!&"));
    println!("sat(\"AA^\") = {} (expected false)", sat("AA^"));
    println!("sat(\"AA!|!\") = {} (expected false)", sat("AA!|!"));
    println!("sat(\"AB&A!&\") = {} (expected false)", sat("AB&A!&"));
}

fn ex08_powerset() {
    title("Exercise 08 - Powerset");
    println!("powerset(vec![1]) = {:?}", powerset(vec![1]));
    println!("powerset(vec![1, 2]) = {:?}", powerset(vec![1, 2]));
    println!("powerset(vec![1, 2, 3]) = {:?}", powerset(vec![1, 2, 3]));
}

fn ex09_eval_set() {
    title("Exercise 09 - Set evaluation");
    println!(
        "eval_set(\"A!\", vec![vec![0, 1, 2]]) = {:?}",
        eval_set("A!", vec![vec![0, 1, 2]])
    );
    println!(
        "eval_set(\"AB&\", vec![vec![0, 1, 2], vec![0, 3, 4]]) = {:?}",
        eval_set("AB&", vec![vec![0, 1, 2], vec![0, 3, 4]])
    );
    println!(
        "eval_set(\"AB|\", vec![vec![0, 1, 2], vec![3, 4, 5]]) = {:?}",
        eval_set("AB|", vec![vec![0, 1, 2], vec![3, 4, 5]])
    );
}

fn ex10_curve() {
    title("Exercise 10 - Curve");
    println!("map(0, 0) = {}", map(0, 0));
    println!("map(1, 0) = {}", map(1, 0));
    println!("map(0, 1) = {}", map(0, 1));
}

fn ex11_reverse_map() {
    title("Exercise 11 - Inverse function");
    println!("reverse_map(0) = {:?}", reverse_map(0.0));
    println!("reverse_map(1) = {:?}", reverse_map(1.0));
    println!("reverse_map(0.5) = {:?}", reverse_map(0.5));
}

fn main() {
    ex00_adder();
    ex01_multiplier();
    ex02_gray_code();
    ex03_eval_formula();
    ex04_truth_table();
    ex05_nnf();
    ex06_cnf();
    ex07_sat();
    ex08_powerset();
    ex09_eval_set();
    ex10_curve();
    ex11_reverse_map();
}
