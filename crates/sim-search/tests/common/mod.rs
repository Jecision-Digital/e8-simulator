//! 共用測試輔助：最小 JSON 解析器（零外部依賴；驗證 .e8meta 結構）。
//!
//! `runtime_and_dedup.rs` 與 `stage2_campaign.rs` 共用此單一副本。

#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Number(value) if value.fract() == 0.0 && *value >= 0.0 => Some(*value as u64),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn parse_json(text: &str) -> JsonValue {
    let mut parser = JsonParser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.value();
    parser.skip_ws();
    assert_eq!(parser.pos, parser.bytes.len(), "trailing bytes after JSON");
    value
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> u8 {
        self.bytes[self.pos]
    }

    fn expect_literal(&mut self, literal: &[u8]) {
        assert_eq!(
            &self.bytes[self.pos..self.pos + literal.len()],
            literal,
            "unexpected JSON literal"
        );
        self.pos += literal.len();
    }

    fn value(&mut self) -> JsonValue {
        self.skip_ws();
        match self.peek() {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => JsonValue::String(self.string()),
            b't' => {
                self.expect_literal(b"true");
                JsonValue::Bool(true)
            }
            b'f' => {
                self.expect_literal(b"false");
                JsonValue::Bool(false)
            }
            b'n' => {
                self.expect_literal(b"null");
                JsonValue::Null
            }
            _ => self.number(),
        }
    }

    fn object(&mut self) -> JsonValue {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == b'}' {
            self.pos += 1;
            return JsonValue::Object(entries);
        }
        loop {
            self.skip_ws();
            let key = self.string();
            self.skip_ws();
            assert_eq!(self.peek(), b':', "expected ':' in JSON object");
            self.pos += 1;
            let value = self.value();
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    break;
                }
                other => panic!("unexpected byte {other} in JSON object"),
            }
        }
        JsonValue::Object(entries)
    }

    fn array(&mut self) -> JsonValue {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == b']' {
            self.pos += 1;
            return JsonValue::Array(items);
        }
        loop {
            items.push(self.value());
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    break;
                }
                other => panic!("unexpected byte {other} in JSON array"),
            }
        }
        JsonValue::Array(items)
    }

    fn string(&mut self) -> String {
        assert_eq!(self.peek(), b'"', "expected JSON string");
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.bytes[self.pos];
            self.pos += 1;
            match byte {
                b'"' => break,
                b'\\' => {
                    let escape = self.bytes[self.pos];
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .expect("utf8 hex");
                            self.pos += 4;
                            let code = u16::from_str_radix(hex, 16).expect("unicode escape");
                            out.push(char::from_u32(u32::from(code)).unwrap_or('\u{fffd}'));
                        }
                        other => panic!("invalid JSON escape {other}"),
                    }
                }
                byte if byte < 0x80 => out.push(byte as char),
                _ => {
                    let start = self.pos - 1;
                    let rest = std::str::from_utf8(&self.bytes[start..]).expect("utf8");
                    let ch = rest.chars().next().expect("non-empty utf8");
                    out.push(ch);
                    self.pos = start + ch.len_utf8();
                }
            }
        }
        out
    }

    fn number(&mut self) -> JsonValue {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && !matches!(
                self.bytes[self.pos],
                b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t'
            )
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).expect("ascii number");
        JsonValue::Number(text.parse::<f64>().expect("valid JSON number"))
    }
}
