use std::iter::Peekable;

use anyhow::{Result, Ok, anyhow};

use crate::tokenizer::Token;

#[derive(Debug, PartialEq, Eq)]
pub enum Tree {
    Numeric(i64),
    BinOp(Op, Box<Tree>, Box<Tree>)    
}

#[derive(Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

pub struct Parser<I>
where 
    I: Iterator<Item = Token>
{
    tokens: Peekable<I>
}

impl<I> Parser<I>
where
    I: Iterator<Item = Token>
{
    pub fn new(iter: I) -> Self {
        Self {
            tokens: iter.peekable()
        }
    }

    pub fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    pub fn next(&mut self) -> Option<Token> {
        self.tokens.next()
    }

    pub fn peek_expect(&mut self) -> Result<&Token> {
        self.peek().ok_or_else(|| anyhow!("out of tokens"))
    }

    pub fn next_expect(&mut self) -> Result<Token> {
        self.next().ok_or_else(|| anyhow!("out of tokens"))
    }

    pub fn consume(&mut self, t: Token) -> Result<Token> {
        if self.next_expect()? == t {
            Ok(t)
        } else {
            Err(anyhow!("unexpected token"))
        }
    }

    pub fn parse(&mut self) -> Result<Tree> {
        self.expr()
    }

    pub fn expr(&mut self) -> Result<Tree> {
        let mut tree = self.mul()?;

        loop {
            match self.peek() {
                Some(t) => match *t {
                    Token::Plus => {
                        self.next_expect()?;
                        tree = Tree::BinOp(Op::Add, Box::new(tree), Box::new(self.mul()?));
                    }
                    Token::Minus => {
                        self.next_expect()?;
                        tree = Tree::BinOp(Op::Sub, Box::new(tree), Box::new(self.mul()?));
                    }
                    _ => return Ok(tree),
                }
                None => return Ok(tree)
            }
        }
    }

    pub fn mul(&mut self) -> Result<Tree> {
        let mut tree = self.unary()?;

        loop {
            match self.peek() {
                Some(t) => match *t {
                    Token::Asterisk => {
                        self.next_expect()?;
                        tree = Tree::BinOp(Op::Mul, Box::new(tree), Box::new(self.unary()?));
                    }
                    Token::Slash => {
                        self.next_expect()?;
                        tree = Tree::BinOp(Op::Div, Box::new(tree), Box::new(self.unary()?));
                    }
                    _ => return Ok(tree),
                }
                None => return Ok(tree),
            }
        }
    }

    pub fn unary(&mut self) -> Result<Tree> {
        match self.peek_expect()? {
            Token::Plus => self.primary(),
            Token::Minus => Ok(Tree::BinOp(
                Op::Sub,
                Box::new(Tree::Numeric(0)),
                Box::new(self.primary()?)
            )),
            _ => self.primary()
        }
    }

    pub fn primary(&mut self) -> Result<Tree> {
        match self.peek_expect()? {
            Token::LParen => {
                self.next();
                let tree = self.expr()?;
                self.consume(Token::RParen)?;
                Ok(tree)
            }
            _ => self.number()
        }
    }

    pub fn number(&mut self) -> Result<Tree> {
        match self.next_expect()? {
            Token::Numeric(x) => Ok(Tree::Numeric(x)),
            _ => Err(anyhow!("unexpected token")),
        }
    }
}

#[test]
fn test() {
    let tokens = [
        Token::Numeric(1),
        Token::Plus,
        Token::Numeric(2),
        Token::Asterisk,
        Token::Numeric(3),
    ];

    let mut parser = Parser::new(tokens.into_iter());


    let tree = parser.parse().unwrap();
    assert_eq!(
        tree,
        Tree::BinOp(
            Op::Add,
            Box::new(Tree::Numeric(1)),
            Box::new(Tree::BinOp(
                Op::Mul,
                Box::new(Tree::Numeric(2)),
                Box::new(Tree::Numeric(3)),
            )),
        )
    );
}
