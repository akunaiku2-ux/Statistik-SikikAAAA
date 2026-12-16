//! Small strict JSON value/parser/serializer layer kept dependency-free while
//! the crate registry is unreachable. Duplicate object keys, invalid UTF-8
//! escapes, non-JSON numbers, and trailing input are rejected.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter, Write as FmtWrite};

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Boolean(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn object() -> Self {
        Self::Object(BTreeMap::new())
    }

    pub fn array() -> Self {
        Self::Array(Vec::new())
    }

    pub fn insert(&mut self, key: impl Into<String>, value: JsonValue) -> bool {
        match self {
            Self::Object(fields) => fields.insert(key.into(), value).is_none(),
            _ => false,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(fields) => fields.get(key),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(fields) => Some(fields),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Number(value) => value.parse().ok(),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Number(value) => value.parse().ok(),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(value) => value.parse().ok().filter(|number: &f64| number.is_finite()),
            _ => None,
        }
    }

    pub fn number_u64(value: u64) -> Self {
        Self::Number(value.to_string())
    }

    pub fn number_usize(value: usize) -> Self {
        Self::Number(value.to_string())
    }

    pub fn number_i64(value: i64) -> Self {
        Self::Number(value.to_string())
    }

    pub fn number_f64(value: f64) -> Result<Self, JsonError> {
        if !value.is_finite() {
            return Err(JsonError::new(0, "non-finite numbers are not valid JSON"));
        }
        let mut encoded = value.to_string();
        if !encoded.contains('.') && !encoded.contains('e') && !encoded.contains('E') {
            encoded.push_str(".0");
        }
        Ok(Self::Number(encoded))
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn array_from(values: impl IntoIterator<Item = JsonValue>) -> Self {
        Self::Array(values.into_iter().collect())
    }

    pub fn to_json(&self) -> String {
        let mut output = String::new();
        write_value(self, &mut output);
        output
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl JsonError {
    fn new(offset: usize, message: impl Into<String>) -> Self {
        Self {
            offset,
            message: message.into(),
        }
    }
}

impl Display for JsonError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl Error for JsonError {}

pub fn parse_json(input: &str) -> Result<JsonValue, JsonError> {
    let mut parser = Parser {
        input: input.as_bytes(),
        position: 0,
    };
    parser.skip_whitespace();
    let value = parser.parse_value(0)?;
    parser.skip_whitespace();
    if parser.position != parser.input.len() {
        return Err(JsonError::new(parser.position, "unexpected trailing input"));
    }
    Ok(value)
}

fn write_value(value: &JsonValue, output: &mut String) {
    match value {
        JsonValue::Null => output.push_str("null"),
        JsonValue::Boolean(value) => output.push_str(if *value { "true" } else { "false" }),
        JsonValue::Number(value) => output.push_str(value),
        JsonValue::String(value) => write_string(value, output),
        JsonValue::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_value(value, output);
            }
            output.push(']');
        }
        JsonValue::Object(fields) => {
            output.push('{');
            for (index, (key, value)) in fields.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_string(key, output);
                output.push(':');
                write_value(value, output);
            }
            output.push('}');
        }
    }
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{001f}' => {
                let _ = write!(output, "\\u{:04x}", character as u32);
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

struct Parser<'a> {
    input: &'a [u8],
    position: usize,
}

impl Parser<'_> {
    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth > 128 {
            return Err(JsonError::new(
                self.position,
                "maximum JSON nesting depth exceeded",
            ));
        }
        self.skip_whitespace();
        match self.input.get(self.position).copied() {
            Some(b'n') => {
                self.expect_literal(b"null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.expect_literal(b"true")?;
                Ok(JsonValue::Boolean(true))
            }
            Some(b'f') => {
                self.expect_literal(b"false")?;
                Ok(JsonValue::Boolean(false))
            }
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(_) => Err(JsonError::new(self.position, "unexpected JSON token")),
            None => Err(JsonError::new(
                self.position,
                "unexpected end of JSON input",
            )),
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.position += 1;
        self.skip_whitespace();
        let mut values = Vec::new();
        if self.take_if(b']') {
            return Ok(JsonValue::Array(values));
        }
        loop {
            values.push(self.parse_value(depth)?);
            self.skip_whitespace();
            if self.take_if(b']') {
                return Ok(JsonValue::Array(values));
            }
            if !self.take_if(b',') {
                return Err(JsonError::new(
                    self.position,
                    "expected ',' or ']' in array",
                ));
            }
            self.skip_whitespace();
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.position += 1;
        self.skip_whitespace();
        let mut fields = BTreeMap::new();
        if self.take_if(b'}') {
            return Ok(JsonValue::Object(fields));
        }
        loop {
            if self.input.get(self.position) != Some(&b'"') {
                return Err(JsonError::new(
                    self.position,
                    "expected string key in object",
                ));
            }
            let key_offset = self.position;
            let key = self.parse_string()?;
            self.skip_whitespace();
            if !self.take_if(b':') {
                return Err(JsonError::new(
                    self.position,
                    "expected ':' after object key",
                ));
            }
            let value = self.parse_value(depth)?;
            if fields.insert(key.clone(), value).is_some() {
                return Err(JsonError::new(
                    key_offset,
                    format!("duplicate object key: {key}"),
                ));
            }
            self.skip_whitespace();
            if self.take_if(b'}') {
                return Ok(JsonValue::Object(fields));
            }
            if !self.take_if(b',') {
                return Err(JsonError::new(
                    self.position,
                    "expected ',' or '}' in object",
                ));
            }
            self.skip_whitespace();
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.position += 1;
        let mut output = String::new();
        let mut chunk_start = self.position;
        loop {
            let byte = match self.input.get(self.position).copied() {
                Some(byte) => byte,
                None => return Err(JsonError::new(self.position, "unterminated string")),
            };
            match byte {
                b'"' => {
                    self.push_utf8_chunk(chunk_start, self.position, &mut output)?;
                    self.position += 1;
                    return Ok(output);
                }
                b'\\' => {
                    self.push_utf8_chunk(chunk_start, self.position, &mut output)?;
                    self.position += 1;
                    let escaped = match self.input.get(self.position).copied() {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{0008}',
                        Some(b'f') => '\u{000c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => {
                            self.position += 1;
                            let codepoint = self.parse_unicode_escape()?;
                            output.push(codepoint);
                            chunk_start = self.position;
                            continue;
                        }
                        Some(_) => {
                            return Err(JsonError::new(self.position, "invalid string escape"));
                        }
                        None => {
                            return Err(JsonError::new(
                                self.position,
                                "unterminated string escape",
                            ));
                        }
                    };
                    output.push(escaped);
                    self.position += 1;
                    chunk_start = self.position;
                }
                0x00..=0x1f => {
                    return Err(JsonError::new(
                        self.position,
                        "unescaped control character in string",
                    ));
                }
                _ => {
                    let tail = std::str::from_utf8(&self.input[self.position..])
                        .map_err(|_| JsonError::new(self.position, "invalid UTF-8 in string"))?;
                    let character = tail
                        .chars()
                        .next()
                        .ok_or_else(|| JsonError::new(self.position, "invalid UTF-8 in string"))?;
                    self.position += character.len_utf8();
                }
            }
        }
    }

    fn push_utf8_chunk(
        &self,
        start: usize,
        end: usize,
        output: &mut String,
    ) -> Result<(), JsonError> {
        let chunk = std::str::from_utf8(&self.input[start..end])
            .map_err(|_| JsonError::new(start, "invalid UTF-8 in string"))?;
        output.push_str(chunk);
        Ok(())
    }

    fn parse_unicode_escape(&mut self) -> Result<char, JsonError> {
        let first = self.parse_hex_quad()?;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            if self.input.get(self.position..self.position + 2) != Some(&b"\\u"[..]) {
                return Err(JsonError::new(
                    self.position,
                    "high surrogate has no low surrogate",
                ));
            }
            self.position += 2;
            let second = self.parse_hex_quad()?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(JsonError::new(self.position - 4, "invalid low surrogate"));
            }
            0x10000 + (((first as u32 - 0xd800) << 10) | (second as u32 - 0xdc00))
        } else if (0xdc00..=0xdfff).contains(&first) {
            return Err(JsonError::new(
                self.position - 4,
                "unexpected low surrogate",
            ));
        } else {
            first as u32
        };
        char::from_u32(scalar)
            .ok_or_else(|| JsonError::new(self.position, "invalid Unicode scalar value"))
    }

    fn parse_hex_quad(&mut self) -> Result<u16, JsonError> {
        let start = self.position;
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = self
                .input
                .get(self.position)
                .copied()
                .and_then(|byte| match byte {
                    b'0'..=b'9' => Some(byte - b'0'),
                    b'a'..=b'f' => Some(byte - b'a' + 10),
                    b'A'..=b'F' => Some(byte - b'A' + 10),
                    _ => None,
                })
                .ok_or_else(|| JsonError::new(self.position, "invalid Unicode escape"))?;
            value = (value << 4) | u16::from(digit);
            self.position += 1;
        }
        if self.position - start != 4 {
            return Err(JsonError::new(start, "invalid Unicode escape"));
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.position;
        self.take_if(b'-');
        match self.input.get(self.position).copied() {
            Some(b'0') => {
                self.position += 1;
                if matches!(self.input.get(self.position).copied(), Some(b'0'..=b'9')) {
                    return Err(JsonError::new(self.position, "leading zero in number"));
                }
            }
            Some(b'1'..=b'9') => {
                self.position += 1;
                while matches!(self.input.get(self.position).copied(), Some(b'0'..=b'9')) {
                    self.position += 1;
                }
            }
            _ => return Err(JsonError::new(self.position, "invalid number")),
        }
        if self.take_if(b'.') {
            let fraction_start = self.position;
            while matches!(self.input.get(self.position).copied(), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if self.position == fraction_start {
                return Err(JsonError::new(
                    self.position,
                    "fraction requires at least one digit",
                ));
            }
        }
        if matches!(self.input.get(self.position).copied(), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.input.get(self.position).copied(), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let exponent_start = self.position;
            while matches!(self.input.get(self.position).copied(), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if self.position == exponent_start {
                return Err(JsonError::new(
                    self.position,
                    "exponent requires at least one digit",
                ));
            }
        }
        let number = std::str::from_utf8(&self.input[start..self.position])
            .map_err(|_| JsonError::new(start, "invalid number encoding"))?
            .to_owned();
        Ok(JsonValue::Number(number))
    }

    fn expect_literal(&mut self, literal: &[u8]) -> Result<(), JsonError> {
        let end = self.position.saturating_add(literal.len());
        if self.input.get(self.position..end) != Some(literal) {
            return Err(JsonError::new(self.position, "invalid JSON literal"));
        }
        self.position = end;
        Ok(())
    }

    fn skip_whitespace(&mut self) {
        while matches!(
            self.input.get(self.position).copied(),
            Some(b' ' | b'\n' | b'\r' | b'\t')
        ) {
            self.position += 1;
        }
    }

    fn take_if(&mut self, byte: u8) -> bool {
        if self.input.get(self.position) == Some(&byte) {
            self.position += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_json, JsonValue};

    #[test]
    fn parses_and_round_trips_nested_json_and_unicode_surrogate_pairs() {
        let source = r#"{"label":"Aceh \uD83C\uDDEE\uD83C\uDDE9","values":[null,true,-1.25e2]}"#;
        let value = parse_json(source).unwrap();
        assert_eq!(
            value.get("label").and_then(JsonValue::as_str),
            Some("Aceh 🇮🇩")
        );
        let round_trip = parse_json(&value.to_json()).unwrap();
        assert_eq!(round_trip, value);
    }

    #[test]
    fn rejects_duplicate_keys_bad_numbers_and_unpaired_surrogates() {
        assert!(parse_json(r#"{"x":1,"x":2}"#).is_err());
        assert!(parse_json("01").is_err());
        assert!(parse_json(r#""\uD800""#).is_err());
        assert!(parse_json(r#""\uDC00""#).is_err());
        assert!(parse_json(r#""\q""#).is_err());
        assert!(parse_json("true false").is_err());
    }

    #[test]
    fn rejects_excessive_nesting_without_recursing_forever() {
        let nested = format!("{}0{}", "[".repeat(129), "]".repeat(129));
        assert!(parse_json(&nested).is_err());
    }

    #[test]
    fn serializes_control_characters_without_invalid_json() {
        let value = JsonValue::string("line\nbreak\u{0001}");
        let encoded = value.to_json();
        assert_eq!(parse_json(&encoded).unwrap(), value);
    }
}
