use dwo::lexer::{lex, LexError};
use dwo::token::Token;


#[test]
fn simple_sum() {
    assert_eq!(
        lex("1+2"),
        Ok(vec![Token::Number(1.0), Token::Plus, Token::Number(2.0)])
    );
}

#[test]
fn spaces_are_skipped() {
    assert_eq!(lex("  7   8 "), Ok(vec![Token::Number(7.0), Token::Number(8.0)]));
}

#[test]
fn decimal_number() {
    assert_eq!(lex("3.14"), Ok(vec![Token::Number(3.14)]));
}

#[test]
fn brackets_and_operators() {
    assert_eq!(
        lex("(4-1)*10"),
        Ok(vec![
            Token::LParen,
            Token::Number(4.0),
            Token::Minus,
            Token::Number(1.0),
            Token::RParen,
            Token::Star,
            Token::Number(10.0),
        ])
    );
}

#[test]
fn empty_input() {
    assert_eq!(lex(""), Ok(vec![]));
}

#[test]
fn unexpected_character_has_column() {
    assert_eq!(lex("2 + $"), Err(LexError::UnexpectedChar { ch: '$', col: 5 }));
}

#[test]
fn column_counts_leading_spaces() {
    assert_eq!(lex("  @"), Err(LexError::UnexpectedChar { ch: '@', col: 3 }));
}

#[test]
fn bad_number_has_column() {
    assert_eq!(
        lex("1.2.3"),
        Err(LexError::BadNumber { text: "1.2.3".to_string(), col: 1 })
    );
}
