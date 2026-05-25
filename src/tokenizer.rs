use std::str::Chars;

use itertools::PutBack;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LeftCurly,
    RightCurly,
    LeftSquare,
    RightSquare,
    Comma,
    Colon,
    String(String),
    Number(f64),
    Keyword(String),
}

#[derive(Debug, thiserror::Error, Clone)]
pub enum TokenizerError {
    #[error("Unexpected symbol [{0}]")]
    UnexpectedSymbol(String),
    #[error("Unexpected escape sequence [{0}]")]
    UnexpectedEscapeSeq(String),
    //#[error("Invalid unicode escape sequence [{0}]")]
    //InvalidUnicodeEscapeSeq(String),
    #[error("Unicode escape sequence not supported")]
    UnicodeEscape,
    #[error("Invalid number [{0}]")]
    InvalidNumber(String),
}

pub struct TokenStream<'a> {
    it: PutBack<Chars<'a>>,
}

impl<'a> From<&'a str> for TokenStream<'a> {
    fn from(v: &'a str) -> Self {
        Self {
            it: itertools::put_back(v.chars()),
        }
    }
}

fn get_string(it: &mut PutBack<Chars>) -> Option<Result<Token, TokenizerError>> {
    let mut s = String::new();
    while let Some(ch) = it.next() {
        match ch {
            '"' => return Some(Ok(Token::String(s))),
            '\\' => {
                let ch = it.next()?;
                match ch {
                    '"' | '\\' | '/' => s.push(ch),
                    'b' => s.push('\x08'),
                    'f' => s.push('\x0C'),
                    'n' => s.push('\n'),
                    'r' => s.push('\r'),
                    't' => s.push('\t'),
                    'u' => return Some(Err(TokenizerError::UnicodeEscape)),
                    _ => {
                        return Some(Err(TokenizerError::UnexpectedEscapeSeq(format!("\\{ch}"))));
                    }
                }
            }
            _ => s.push(ch),
        }
    }
    None
}

fn get_keyword(it: &mut PutBack<Chars>) -> Option<Result<Token, TokenizerError>> {
    let mut s = String::new();
    while let Some(ch) = it.next() {
        match ch {
            'a'..='z' | 'A'..='Z' | '_' => s.push(ch),
            _ => {
                it.put_back(ch);
                break;
            }
        }
    }
    Some(Ok(Token::Keyword(s)))
}

fn get_number(it: &mut PutBack<Chars>) -> Option<Result<Token, TokenizerError>> {
    let mut s = String::new();
    while let Some(ch) = it.next() {
        match ch {
            '+' | '-' | '0'..='9' | '.' | 'E' | 'e' => s.push(ch),
            _ => {
                it.put_back(ch);
                break;
            }
        }
    }

    if let Ok(f) = s.parse::<f64>() {
        Some(Ok(Token::Number(f)))
    } else {
        Some(Err(TokenizerError::InvalidNumber(s)))
    }
}

impl<'a> Iterator for TokenStream<'a> {
    type Item = Result<Token, TokenizerError>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(ch) = self.it.next() {
            if matches!(ch, ' ' | '\n' | '\r' | '\t') {
                continue;
            }

            return match ch {
                '{' => Some(Ok(Token::LeftCurly)),
                '}' => Some(Ok(Token::RightCurly)),
                '[' => Some(Ok(Token::LeftSquare)),
                ']' => Some(Ok(Token::RightSquare)),
                ',' => Some(Ok(Token::Comma)),
                ':' => Some(Ok(Token::Colon)),
                '"' => get_string(&mut self.it),
                '+' | '-' | '0'..='9' | '.' | 'E' | 'e' => {
                    self.it.put_back(ch);
                    get_number(&mut self.it)
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    self.it.put_back(ch);
                    get_keyword(&mut self.it)
                }
                _ => Some(Err(TokenizerError::UnexpectedSymbol(ch.to_string()))),
            };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_curly() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("{").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::LeftCurly]);
        Ok(())
    }

    #[test]
    fn right_curly() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("}").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::RightCurly]);
        Ok(())
    }

    #[test]
    fn left_square() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("[").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::LeftSquare]);
        Ok(())
    }

    #[test]
    fn right_square() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("]").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::RightSquare]);
        Ok(())
    }

    #[test]
    fn comma() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from(",").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::Comma]);
        Ok(())
    }

    #[test]
    fn colon() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from(":").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::Colon]);
        Ok(())
    }

    #[test]
    fn string() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("\"Hello World\"").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::String("Hello World".to_string())]);
        Ok(())
    }

    #[test]
    fn escaped_string() -> Result<(), TokenizerError> {
        let stream = TokenStream::from(r#""my\r\n\"first\tstring\b\fend""#);
        let tokens = stream.collect::<Result<Vec<_>, _>>()?;
        assert_eq!(
            tokens,
            vec![Token::String(
                "my\r\n\"first\tstring\x08\x0Cend".to_string()
            )]
        );
        Ok(())
    }

    #[test]
    fn number() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("3.14").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::Number(3.14)]);
        Ok(())
    }

    #[test]
    fn keyword() -> Result<(), TokenizerError> {
        let tokens = TokenStream::from("deadbeef").collect::<Result<Vec<_>, _>>()?;
        assert_eq!(tokens, vec![Token::Keyword("deadbeef".to_string())]);
        Ok(())
    }

    #[test]
    fn tokens() -> Result<(), TokenizerError> {
        let stream = TokenStream::from("{[ true, false \"test\": 3.14]}");
        let tokens = stream.collect::<Result<Vec<_>, _>>()?;
        assert_eq!(
            tokens,
            vec![
                Token::LeftCurly,
                Token::LeftSquare,
                Token::Keyword("true".to_string()),
                Token::Comma,
                Token::Keyword("false".to_string()),
                Token::String("test".to_string()),
                Token::Colon,
                Token::Number(3.14),
                Token::RightSquare,
                Token::RightCurly
            ]
        );
        Ok(())
    }
}
