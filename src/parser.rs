use indexmap::IndexMap;
use itertools::PutBack;

use crate::JsonValue;
use crate::tokenizer::{Token, TokenStream, TokenizerError};

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("Tokenizer error. {0}")]
    Tokenizer(#[from] TokenizerError),

    #[error("Unexpected end of stream")]
    UnexpectedEndOfStream,
    #[error("Unexpected token [{0:?}]")]
    UnexpectedToken(Token),
}

fn parse_object(it: &mut PutBack<TokenStream>) -> Result<JsonValue, ParserError> {
    let mut obj = IndexMap::new();

    while let Some(t) = it.next() {
        let t = t?;
        match t {
            Token::RightCurly => return Ok(JsonValue::Object(obj)),
            Token::Comma => (),
            Token::String(key) => {
                let t = it.next().ok_or(ParserError::UnexpectedEndOfStream)??;
                if t != Token::Colon {
                    return Err(ParserError::UnexpectedToken(t));
                }
                let value = parse_value(it)?;
                _ = obj.insert(key, value);
            }
            Token::LeftCurly
            | Token::LeftSquare
            | Token::RightSquare
            | Token::Colon
            | Token::Number(_)
            | Token::Keyword(_) => return Err(ParserError::UnexpectedToken(t)),
        }
    }

    Err(ParserError::UnexpectedEndOfStream)
}

fn parse_array(it: &mut PutBack<TokenStream>) -> Result<JsonValue, ParserError> {
    let mut arr = Vec::new();

    while let Some(t) = it.next() {
        match &t {
            Ok(token) => match token {
                Token::RightSquare => return Ok(JsonValue::Array(arr)),
                Token::Comma => (),
                _ => {
                    it.put_back(t);
                    arr.push(parse_value(it)?)
                }
            },
            Err(err) => return Err(ParserError::Tokenizer(err.clone())),
        }
    }

    Err(ParserError::UnexpectedEndOfStream)
}

fn parse_value(it: &mut PutBack<TokenStream>) -> Result<JsonValue, ParserError> {
    let t = it.next().ok_or(ParserError::UnexpectedEndOfStream)??;
    match t {
        Token::LeftCurly => parse_object(it),
        Token::LeftSquare => parse_array(it),
        Token::String(v) => Ok(JsonValue::String(v)),
        Token::Number(v) => Ok(JsonValue::Number(v)),
        Token::Keyword(kw) => match kw.as_str() {
            "true" => Ok(JsonValue::Bool(true)),
            "false" => Ok(JsonValue::Bool(false)),
            "null" => Ok(JsonValue::Null),
            _ => Err(ParserError::UnexpectedToken(Token::Keyword(kw))),
        },
        Token::RightCurly | Token::RightSquare | Token::Comma | Token::Colon => {
            Err(ParserError::UnexpectedToken(t))
        }
    }
}

pub fn parse(src: &str) -> Result<JsonValue, ParserError> {
    let mut stream = itertools::put_back(TokenStream::from(src));
    parse_value(&mut stream)
}

#[cfg(test)]
mod tests {
    use indexmap::indexmap;

    use super::*;

    #[test]
    fn null() -> Result<(), ParserError> {
        let json = parse("null")?;
        assert_eq!(json, JsonValue::Null);
        Ok(())
    }

    #[test]
    fn bool_true() -> Result<(), ParserError> {
        let json = parse("true")?;
        assert_eq!(json, JsonValue::Bool(true));
        Ok(())
    }

    #[test]
    fn bool_false() -> Result<(), ParserError> {
        let json = parse("false")?;
        assert_eq!(json, JsonValue::Bool(false));
        Ok(())
    }

    #[test]
    fn string() -> Result<(), ParserError> {
        let json = parse("\"Hello World\"")?;
        assert_eq!(json, JsonValue::String("Hello World".to_string()));
        Ok(())
    }

    #[test]
    fn number() -> Result<(), ParserError> {
        let json = parse("42")?;
        assert_eq!(json, JsonValue::Number(42.0));
        Ok(())
    }

    #[test]
    fn object() -> Result<(), ParserError> {
        let json = parse("{ \"foo\": true, \"bar\": 42 }")?;
        assert_eq!(
            json,
            JsonValue::Object(indexmap! {
                "foo".to_owned() => JsonValue::Bool(true),
                "bar".to_owned() => JsonValue::Number(42.0)
            })
        );
        Ok(())
    }

    #[test]
    fn array() -> Result<(), ParserError> {
        let json = parse(r#"["foo", "bar", "baz"]"#)?;
        assert_eq!(
            json,
            JsonValue::Array(vec![
                JsonValue::String("foo".to_string()),
                JsonValue::String("bar".to_string()),
                JsonValue::String("baz".to_string()),
            ])
        );
        Ok(())
    }
}
