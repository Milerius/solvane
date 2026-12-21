//! Web builds fetch the shared five-column catalog alongside scene assets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use i18n::translate;

#[cfg(any(test, target_arch = "wasm32"))]
type Row = [&'static str; 6];

#[cfg(any(test, target_arch = "wasm32"))]
fn index(text: &'static str) -> Option<Vec<Row>> {
    let mut rows = Vec::<Row>::new();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let row: Row = std::array::from_fn(|_| fields.next().unwrap_or_default());
        if fields.next().is_some()
            || row.contains(&"")
            || rows.last().is_some_and(|r| r[0] >= row[0])
        {
            return None;
        }
        rows.push(row);
    }
    (!rows.is_empty()).then_some(rows)
}

#[cfg(target_arch = "wasm32")]
static CATALOG: std::sync::OnceLock<Vec<Row>> = std::sync::OnceLock::new();

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
/// Install the published UTF-8 catalog before the first frame.
pub fn install_catalog(text: String, collision: Vec<u8>) -> crate::JsResult {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if !sim_core::dawnbreak_map::install_collision(collision) {
        return Err("map mismatch".into());
    }
    let rows = index(TEXT.get_or_init(|| text)).ok_or("invalid catalog")?;
    CATALOG.set(rows).map_err(|_| "duplicate catalog".into())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn translate(locale: i18n::Locale, key: &str) -> &'static str {
    let Some(rows) = CATALOG.get() else { return "" };
    rows.binary_search_by_key(&key, |r| r[0])
        .map_or("", |i| rows[i][locale as usize + 1])
}

#[test]
fn rejects_partial_or_unsorted_catalogs() {
    assert_eq!(index("a\t1\t2\t3\t4\t5\n").map(|r| r[0][5]), Some("5"));
    for text in ["", "a\t1", "b\t1\t2\t3\t4\t5\na\t1\t2\t3\t4\t5"] {
        assert!(index(text).is_none());
    }
}
