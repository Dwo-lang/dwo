use crate::token::Token;
use std::fmt;

// What can go wrong while reading the text
#[derive(Debug, PartialEq)]
pub enum LexError {
    UnexpectedChar { ch: char, col: usize },
    BadNumber { text: String, col: usize },
}

// How an error is shown to a person.
impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LexError::UnexpectedChar { ch, col } => {
                write!(f, "unexpected character '{}' at column {}", ch, col)
            }
            LexError::BadNumber { text, col } => {
                write!(f, "bad number '{}' at column {}", text, col)
            }
        }
    }
}

// Turns text into a list of tokens
pub fn lex(input: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new(); // The list we will return
    let mut chars = input.chars().enumerate().peekable(); // can peek at

    // look at the next character. stop when the text ends.
    while let Some(&(i, c)) = chars.peek() {
        let col = i + 1; // columns start at 1 for people
        if c.is_whitespace() {
            // A space is not a token. skip it
            chars.next();
        } else if c.is_ascii_digit() || c == '.' {
            // A number: collect all its digits
            let mut text = String::new();
            while let Some(&(_, d)) = chars.peek() {
                if d.is_ascii_digit() || d == '.' {
                    text.push(d); // keep this digit
                    chars.next(); // move to the next one
                } else {
                    break; // the number has ended
                }
            }
            // "12" becomes the number 12.0
            let value: f64 = match text.parse() {
                Ok(v) => v,
                Err(_) => return Err(LexError::BadNumber { text, col }),
            };
            tokens.push(Token::Number(value));
        } else {
            // A symbol like + or ( : pick its token
            let token = match c {
                '+' => Token::Plus,
                '-' => Token::Minus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '(' => Token::LParen,
                ')' => Token::RParen,
                _ => return Err(LexError::UnexpectedChar { ch: c, col }),
            };
            tokens.push(token);
            chars.next(); // now we take the symbol
        }
    }
    Ok(tokens) // give back the list
}
