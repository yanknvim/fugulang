#[derive(PartialEq, Eq, Debug)]
pub enum Token {
    Numeric(i64),
    Plus,
    Minus,
    Asterisk,
    Slash,
    LParen,
    RParen,
}

pub fn tokenize(s: String) -> Vec<Token> {
    let mut chars = s.chars().peekable();
    let mut tokens = Vec::new();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\n' | '\t' | '\r' => {
                chars.next();
            }
            '1'..='9' => {
                let mut num_str = String::new();
                while let Some(c) = chars.peek() && c.is_ascii_digit() {
                    num_str.push(chars.next().unwrap())
                }

                tokens.push(Token::Numeric(num_str.parse::<i64>().unwrap()));
            }
            '+' => {
                tokens.push(Token::Plus);
                chars.next();
            }
            '-' => {
                tokens.push(Token::Minus);
                chars.next();
            }
            '*' => {
                tokens.push(Token::Asterisk);
                chars.next();
            }
            '/' => {
                tokens.push(Token::Slash);
                chars.next();
            }
            '(' => {
                tokens.push(Token::LParen);
                chars.next();
            }
            ')' => {
                tokens.push(Token::RParen);
                chars.next();
            }
            _ => unimplemented!()
        }
    }

    tokens
}

#[test]
fn test() {
    assert_eq!(
        tokenize("1   + 3 *5".to_string()),
        vec![
            Token::Numeric(1),
            Token::Plus,
            Token::Numeric(3),
            Token::Asterisk,
            Token::Numeric(5)
        ]
    );
}
