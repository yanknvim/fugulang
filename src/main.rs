mod tokenizer;
mod parser;
mod eval;

fn main() {
    let c = "1 + 2 * (4 -2)";

    let tokens = tokenizer::tokenize(c.into());
    let mut p = parser::Parser::new(tokens.into_iter());
    let tree = p.parse().unwrap();

    println!("{}", eval::eval(tree));
}
