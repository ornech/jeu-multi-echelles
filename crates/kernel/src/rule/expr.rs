//! Infix expression of a calculation step (specs/noyau/chargeur-de-regles.md, section 3).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::iter::Peekable;
use serde::Serialize;

/// Syntax tree of an expression. There is no numeric literal: a number is a parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Expr {
    Name(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    FloorDiv(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
    Lookup { table: String, keys: Vec<Expr> },
}

/// Why a text is not an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprError {
    NumericLiteral,
    Invalid,
    /// A call to an operation outside the list; carries its name.
    UnknownOperation(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Name(String),
    Open,
    Close,
    Comma,
    Plus,
    Minus,
    Star,
}

/// True when `text` is a name of the grammar: a lowercase letter, then lowercase letters, digits or `_`.
pub fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(is_name_char)
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
}

fn tokenize(text: &str) -> Result<Vec<Token>, ExprError> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        tokens.push(match c {
            '(' => Token::Open,
            ')' => Token::Close,
            ',' => Token::Comma,
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            c if c.is_whitespace() => continue,
            c if c.is_ascii_digit() => return Err(ExprError::NumericLiteral),
            c if c.is_ascii_lowercase() => {
                let mut name = String::from(c);
                while let Some(next) = chars.next_if(|&n| is_name_char(n)) {
                    name.push(next);
                }
                Token::Name(name)
            }
            _ => return Err(ExprError::Invalid),
        });
    }
    Ok(tokens)
}

/// Parses a whole expression; any trailing token is an error.
pub fn parse_expr(text: &str) -> Result<Expr, ExprError> {
    let mut parser = Parser {
        tokens: tokenize(text)?.into_iter().peekable(),
    };
    let expr = parser.expr()?;
    match parser.tokens.next() {
        None => Ok(expr),
        Some(_) => Err(ExprError::Invalid),
    }
}

/// An operation of exactly two arguments, the first one already taken.
fn binary(
    operation: fn(Box<Expr>, Box<Expr>) -> Expr,
    first: Expr,
    mut others: impl Iterator<Item = Expr>,
) -> Result<Expr, ExprError> {
    match (others.next(), others.next()) {
        (Some(second), None) => Ok(operation(Box::new(first), Box::new(second))),
        _ => Err(ExprError::Invalid),
    }
}

struct Parser {
    tokens: Peekable<vec::IntoIter<Token>>,
}

impl Parser {
    /// `expr = term { ("+" | "-") term }`, left associative.
    fn expr(&mut self) -> Result<Expr, ExprError> {
        let mut left = self.term()?;
        while let Some(op) = self
            .tokens
            .next_if(|t| matches!(t, Token::Plus | Token::Minus))
        {
            let right = Box::new(self.term()?);
            left = if op == Token::Plus {
                Expr::Add(Box::new(left), right)
            } else {
                Expr::Sub(Box::new(left), right)
            };
        }
        Ok(left)
    }

    /// `term = factor { "*" factor }`.
    fn term(&mut self) -> Result<Expr, ExprError> {
        let mut left = self.factor()?;
        while self.tokens.next_if_eq(&Token::Star).is_some() {
            left = Expr::Mul(Box::new(left), Box::new(self.factor()?));
        }
        Ok(left)
    }

    /// `factor = name | "(" expr ")" | call`.
    fn factor(&mut self) -> Result<Expr, ExprError> {
        match self.tokens.next() {
            Some(Token::Name(name)) => {
                if self.tokens.next_if_eq(&Token::Open).is_some() {
                    self.call(name)
                } else {
                    Ok(Expr::Name(name))
                }
            }
            Some(Token::Open) => {
                let inner = self.expr()?;
                self.expect(&Token::Close)?;
                Ok(inner)
            }
            _ => Err(ExprError::Invalid),
        }
    }

    /// Arguments of a call, the opening parenthesis already read.
    fn call(&mut self, operation: String) -> Result<Expr, ExprError> {
        if !matches!(operation.as_str(), "floor_div" | "lookup" | "max") {
            return Err(ExprError::UnknownOperation(operation));
        }
        let mut arguments = vec![self.expr()?];
        while self.tokens.next_if_eq(&Token::Comma).is_some() {
            arguments.push(self.expr()?);
        }
        self.expect(&Token::Close)?;
        let mut arguments = arguments.into_iter();
        match (operation.as_str(), arguments.next()) {
            ("floor_div", Some(first)) => binary(Expr::FloorDiv, first, arguments),
            ("max", Some(first)) => binary(Expr::Max, first, arguments),
            ("lookup", Some(Expr::Name(table))) => {
                let keys: Vec<Expr> = arguments.collect();
                if keys.is_empty() {
                    return Err(ExprError::Invalid);
                }
                Ok(Expr::Lookup { table, keys })
            }
            _ => Err(ExprError::Invalid),
        }
    }

    fn expect(&mut self, token: &Token) -> Result<(), ExprError> {
        self.tokens
            .next_if_eq(token)
            .map(|_| ())
            .ok_or(ExprError::Invalid)
    }
}
