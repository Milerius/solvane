//! Small borrowed tree for the exporter subset. Keep Unicode escapes in metadata verbatim.
use super::Result;

// The exporter writes JSON numbers. Use the host's whole-string conversion
// on the web so we don't ship another decimal parser and its powers of ten.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Number)]
    fn decimal(text: &str) -> f32;
}

#[cfg(not(target_arch = "wasm32"))]
fn decimal(text: &str) -> f32 {
    text.parse().unwrap_or(f32::NAN)
}

pub struct Value<'a> {
    pub text: &'a str,
    items: Vec<(&'a str, Self)>,
}

fn eat(src: &mut &str, c: char) -> bool {
    *src = src.trim_ascii_start();
    if let Some(tail) = src.strip_prefix(c) {
        *src = tail;
        true
    } else {
        false
    }
}

fn string<'a>(src: &mut &'a str) -> Result<&'a str> {
    if !eat(src, '"') {
        return Err("expected string");
    }
    let end = src
        .bytes()
        .position(|b| b == b'"')
        .ok_or("unterminated string")?;
    let s = &src[..end];
    // The generator contains a JSON-escaped bullet. Identifiers remain literal ASCII.
    for escape in s.as_bytes().split(|&b| b == b'\\').skip(1) {
        if !escape.starts_with(b"u")
            || !escape
                .get(1..5)
                .is_some_and(|v| v.iter().all(u8::is_ascii_hexdigit))
        {
            return Err("unsupported escape");
        }
    }
    *src = &src[end + 1..];
    Ok(s)
}

impl<'a> Value<'a> {
    pub fn parse(src: &mut &'a str, depth: u8) -> Result<Self> {
        if depth > 16 {
            return Err("nested GLB");
        }
        let mut items = Vec::new();
        let object = eat(src, '{');
        let text = if object || eat(src, '[') {
            let close = if object { '}' } else { ']' };
            if !eat(src, close) {
                loop {
                    let key = if object {
                        let k = string(src)?;
                        if !eat(src, ':') {
                            return Err("missing colon");
                        }
                        k
                    } else {
                        ""
                    };
                    items.push((key, Self::parse(src, depth + 1)?));
                    if eat(src, close) {
                        break;
                    }
                    if !eat(src, ',') {
                        return Err("missing comma");
                    }
                }
            }
            if object { "{" } else { "[" }
        } else if src.starts_with('"') {
            string(src)?
        } else {
            let len = src
                .bytes()
                .position(|b| matches!(b, b',' | b'}' | b']' | b' ' | b'\r' | b'\n' | b'\t'))
                .unwrap_or(src.len());
            if len == 0 {
                return Err("missing value");
            }
            let (token, tail) = src.split_at(len);
            *src = tail;
            token
        };
        Ok(Self { text, items })
    }

    pub fn get(&self, key: &str) -> Option<&Self> {
        self.items.iter().find(|p| p.0 == key).map(|p| &p.1)
    }

    pub fn field(&self, key: &str) -> Result<&Self> {
        self.get(key).ok_or("missing glTF field")
    }

    pub fn index(&self) -> Result<usize> {
        self.text.parse().map_err(|_| "invalid index")
    }

    pub fn id(&self, key: &str) -> Result<usize> {
        self.field(key)?.index()
    }

    pub fn number(&self) -> Result<f32> {
        // Number also accepts empty strings, whitespace and radix prefixes.
        if self.text.is_empty()
            || !self
                .text
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E'))
        {
            return Err("invalid float");
        }
        let value = decimal(self.text);
        value.is_finite().then_some(value).ok_or("invalid float")
    }

    pub fn elements(&self) -> Result<impl ExactSizeIterator<Item = &Self>> {
        if self.text != "[" {
            return Err("expected array");
        }
        Ok(self.items.iter().map(|p| &p.1))
    }

    pub fn at(&self, index: usize) -> Result<&Self> {
        self.elements()?.nth(index).ok_or("invalid array index")
    }

    pub fn array<T>(&self, mut f: impl FnMut(&Self) -> Result<T>) -> Result<Vec<T>> {
        let items = self.elements()?;
        let mut values = Vec::with_capacity(items.len());
        for item in items {
            values.push(f(item)?);
        }
        Ok(values)
    }

    pub fn vector<const N: usize>(&self, key: &str, mut default: [f32; N]) -> Result<[f32; N]> {
        if let Some(v) = self.get(key) {
            if v.items.len() != N {
                return Err("wrong vector size");
            }
            for (out, (_, x)) in default.iter_mut().zip(&v.items) {
                *out = x.number()?;
            }
        }
        Ok(default)
    }
}

#[test]
fn decimal_fields_require_finite_whole_tokens() -> Result<()> {
    for mut token in [
        "0x10", "0b11", "1.5x", "1e", "1e50", "NaN", "\"\"", "\" 1\"",
    ] {
        assert_eq!(Value::parse(&mut token, 0)?.number(), Err("invalid float"));
    }
    let value = Value::parse(&mut "-1.25e-2", 0)?.number()?;
    assert_eq!(value.to_bits(), (-0.0125_f32).to_bits());
    Ok(())
}
