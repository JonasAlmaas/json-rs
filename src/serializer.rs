use std::io::Write;

use indexmap::IndexMap;

use crate::JsonValue;

fn ser_object(
    out: &mut impl Write,
    obj: &IndexMap<String, JsonValue>,
) -> Result<(), std::io::Error> {
    out.write_all(b"{")?;

    for (ix, (key, value)) in obj.iter().enumerate() {
        if ix > 0 {
            out.write_all(b",")?;
        }
        ser_string(out, key)?;
        out.write_all(b":")?;
        ser_value(out, value)?;
    }

    out.write_all(b"}")
}

fn ser_array(out: &mut impl Write, arr: &[JsonValue]) -> Result<(), std::io::Error> {
    out.write_all(b"[")?;
    for (ix, v) in arr.iter().enumerate() {
        if ix > 0 {
            out.write_all(b",")?;
        }
        ser_value(out, v)?;
    }
    out.write_all(b"]")
}

fn ser_string(out: &mut impl Write, s: &str) -> Result<(), std::io::Error> {
    out.write_all(b"\"")?;
    for ch in s.chars() {
        match ch {
            '"' => out.write_all(b"\\\"")?,
            '\\' => out.write_all(b"\\\\")?,
            '/' => out.write_all(b"\\/")?,
            '\x08' => out.write_all(b"\\b")?,
            '\x0C' => out.write_all(b"\\f")?,
            '\n' => out.write_all(b"\\n")?,
            '\r' => out.write_all(b"\\r")?,
            '\t' => out.write_all(b"\\t")?,
            _ => {
                if ch.is_ascii() {
                    out.write_fmt(format_args!("{ch}"))?;
                } else {
                    out.write_fmt(format_args!("\\u{:04X}", ch as u32))?;
                }
            }
        }
    }
    out.write_all(b"\"")
}

fn ser_number(out: &mut impl Write, v: f64) -> Result<(), std::io::Error> {
    out.write_fmt(format_args!("{v}"))
}

fn ser_value(out: &mut impl Write, v: &JsonValue) -> Result<(), std::io::Error> {
    match v {
        JsonValue::Object(v) => ser_object(out, v),
        JsonValue::Array(v) => ser_array(out, v),
        JsonValue::String(v) => ser_string(out, v),
        JsonValue::Number(v) => ser_number(out, *v),
        JsonValue::Bool(v) => out.write_all(if *v { b"true" } else { b"false" }),
        JsonValue::Null => out.write_all(b"null"),
    }
}

impl JsonValue {
    pub fn serialize(&self, out: &mut impl Write) -> Result<(), std::io::Error> {
        ser_value(out, self)
    }
}

#[cfg(test)]
mod tests {
    use indexmap::indexmap;

    use super::*;

    #[test]
    fn null() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::Null.serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, "null");
        Ok(())
    }

    #[test]
    fn bool_true() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::Bool(true).serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, "true");
        Ok(())
    }

    #[test]
    fn bool_false() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::Bool(false).serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, "false");
        Ok(())
    }

    #[test]
    fn string() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::String("Hello World".to_string()).serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, "\"Hello World\"");
        Ok(())
    }

    #[test]
    fn escaped_string() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::String("Hello\nWorld\\\"\t".to_string()).serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, r#""Hello\nWorld\\\"\t""#);
        Ok(())
    }

    #[test]
    fn number() -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        JsonValue::Number(3.14).serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, "3.14");
        Ok(())
    }

    #[test]
    fn object() -> Result<(), std::io::Error> {
        let v = JsonValue::Object(indexmap! {
            "foo".to_owned() => JsonValue::Bool(true),
            "bar".to_owned() => JsonValue::Number(3.14)
        });
        let mut buf = Vec::new();
        v.serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, r#"{"foo":true,"bar":3.14}"#);
        Ok(())
    }

    #[test]
    fn array() -> Result<(), std::io::Error> {
        let v = JsonValue::Array(vec![
            JsonValue::String("foo".to_string()),
            JsonValue::String("bar".to_string()),
            JsonValue::String("baz".to_string()),
        ]);
        let mut buf = Vec::new();
        v.serialize(&mut buf)?;
        let s = String::from_utf8_lossy(&buf);
        assert_eq!(s, r#"["foo","bar","baz"]"#);
        Ok(())
    }
}
