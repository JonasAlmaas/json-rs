use indexmap::IndexMap;

pub mod parser;
pub mod serializer;
pub mod tokenizer;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Object(IndexMap<String, JsonValue>),
    Array(Vec<JsonValue>),
    String(String),
    Number(f64),
    Bool(bool),
    Null,
}

impl TryFrom<&str> for JsonValue {
    type Error = parser::ParserError;

    fn try_from(v: &str) -> Result<Self, Self::Error> {
        parser::parse(v)
    }
}
