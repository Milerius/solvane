//! Pack each key once with its five translations, indexed by UTF-8 byte offsets.

use std::{collections::BTreeMap, env, error::Error, fs, path::PathBuf};

// UTF-8 never contains 0xff. Use it to introduce a byte count and a little-endian
// u16 offset into already decoded text. Only matches longer than the four-byte
// reference are worth copying. The existing row index bounds the catalog to 64 KiB.
fn pack(text: &[u8]) -> Result<Vec<u8>, std::num::TryFromIntError> {
    let mut prefixes = BTreeMap::<&[u8], Vec<usize>>::new();
    let mut packed = Vec::new();
    let mut pos = 0;
    for (i, prefix) in text.windows(5).enumerate() {
        let starts = prefixes.entry(prefix).or_default();
        if i == pos {
            let (len, start) = starts
                .iter()
                .map(|&start| {
                    let len = text[start..i]
                        .iter()
                        .zip(&text[i..])
                        .take(usize::from(u8::MAX))
                        .take_while(|(a, b)| a == b)
                        .count();
                    (len, start)
                })
                .max()
                .unwrap_or_default();
            if len > 4 {
                packed.extend([0xff, u8::try_from(len)?]);
                packed.extend(u16::try_from(start)?.to_le_bytes());
                pos += len;
            } else {
                packed.push(text[i]);
                pos += 1;
            }
        }
        starts.push(i);
    }
    packed.extend_from_slice(&text[pos..]);
    Ok(packed)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut rows = BTreeMap::<String, [String; 5]>::new();
    for (column, lang) in ["en", "fr", "es", "pt", "ja"].into_iter().enumerate() {
        let path = format!("locales/{lang}.ftl");
        println!("cargo:rerun-if-changed={path}");
        for line in fs::read_to_string(path)?.lines() {
            if let Some((key, value)) = line.split_once('=') {
                let row = rows.entry(key.trim().to_owned()).or_default();
                if !row[column].is_empty() {
                    return Err(format!("duplicate {lang} key {key}").into());
                }
                value.trim().clone_into(&mut row[column]);
            }
        }
    }
    let mut text = String::new();
    let mut offsets = Vec::new();
    for (key, values) in rows {
        if values.iter().any(String::is_empty) {
            return Err(format!("missing translation for {key}").into());
        }
        let mut row = [0_u16; 7];
        row[0] = u16::try_from(text.len())?;
        text.push_str(&key);
        for (i, value) in values.iter().enumerate() {
            row[i + 1] = u16::try_from(text.len())?;
            text.push_str(value);
        }
        row[6] = u16::try_from(text.len())?;
        offsets.push(row);
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out.join("catalog.bin"), pack(text.as_bytes())?)?;
    fs::write(
        out.join("catalog.rs"),
        format!("const ROWS: &[[u16; 7]] = &{offsets:?};\n"),
    )?;
    Ok(())
}
