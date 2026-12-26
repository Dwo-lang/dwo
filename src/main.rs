mod lexer;
mod token;

fn main() {
    let inputs = ["12 + 3.5 * (4 - 1)", "2 + $", "1.2.3 + 4"];
    for text in inputs {
        match lexer::lex(text) {
            Ok(tokens) => println!("{:?}", tokens),
            Err(e) => println!("error: {}", e),
        }
    }
}
