//! Span expansion and header paths shared by native, ARIA and repeated DOM tables.
use serde_json::{json, Map, Value};

/// Input: `{locale, rows: [[{text, header, rowspan?, colspan?, column?}]]}`.
/// Columns are one-based (aria-colindex); absent cells stay null, never slide left.
pub fn merge(material: &Value) -> Result<Value, String> {
    let source = material["rows"]
        .as_array()
        .ok_or("table rows missing; select a table/grid container")?;
    let locale = material["locale"].as_str().unwrap_or("en-US");
    let mut grid: Vec<Vec<Option<(String, bool)>>> = vec![vec![]; source.len()];
    let mut header_rows = vec![];
    for (r, row) in source.iter().enumerate() {
        let cells = row.as_array().ok_or("invalid table row")?;
        let mut col = 0;
        let is_header = !cells.is_empty() && cells.iter().all(|c| c["header"] == true);
        header_rows.push(is_header);
        for cell in cells {
            if let Some(index) = cell["column"].as_u64().filter(|n| *n > 0) {
                col = index as usize - 1;
            }
            while grid[r].get(col).is_some_and(Option::is_some) {
                col += 1;
            }
            let cols = cell["colspan"].as_u64().unwrap_or(1).max(1) as usize;
            let rows = cell["rowspan"].as_u64().unwrap_or(1) as usize;
            let rows = if rows == 0 { source.len() - r } else { rows };
            if col.saturating_add(cols) > 4096 || rows > 65536 {
                return Err("table spans exceed supported size; choose a smaller table".into());
            }
            let value = (
                cell["text"].as_str().unwrap_or("").to_string(),
                cell["header"] == true,
            );
            for line in grid.iter_mut().skip(r).take(rows) {
                line.resize(line.len().max(col + cols), None);
                for slot in &mut line[col..col + cols] {
                    if slot.is_some() {
                        return Err(
                            "overlapping table spans; inspect read_lines for this table".into()
                        );
                    }
                    *slot = Some(value.clone());
                }
            }
            col += cols;
        }
    }
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    let mut headers = Vec::new();
    for col in 0..width {
        let mut path = Vec::new();
        for (r, row) in grid.iter().enumerate() {
            if !header_rows[r] {
                continue;
            }
            if let Some(Some((text, _))) = row.get(col) {
                if !text.is_empty() && path.last() != Some(text) {
                    path.push(text.clone());
                }
            }
        }
        let label = source
            .iter()
            .filter_map(Value::as_array)
            .filter_map(|r| r.get(col))
            .find_map(|c| c["label"].as_str().filter(|s| !s.is_empty()));
        let base = if path.is_empty() {
            label
                .map(str::to_owned)
                .unwrap_or_else(|| format!("column_{}", col + 1))
        } else {
            path.join(" / ")
        };
        let mut header = base.clone();
        let mut suffix = 2;
        while headers.contains(&header) {
            header = format!("{base} [{suffix}]");
            suffix += 1;
        }
        headers.push(header);
    }
    let mut result = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        if header_rows[r] {
            continue;
        }
        let mut dict = Map::new();
        for (col, header) in headers.iter().enumerate() {
            dict.insert(
                header.clone(),
                match row.get(col).and_then(Option::as_ref) {
                    Some((text, _)) => crate::typed::cell(text, locale),
                    None => json!({"raw":null,"typed":null}),
                },
            );
        }
        if !dict.is_empty() {
            result.push(Value::Object(dict));
        }
    }
    Ok(Value::Array(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spans_preserve_season_and_duplicate_values() {
        let v=merge(&json!({"rows":[
            [{"text":"Player","header":true,"rowspan":2},{"text":"2025–26","header":true,"colspan":2}],
            [{"text":"Assists","header":true},{"text":"Points","header":true}],
            [{"text":"Alice","rowspan":2},{"text":"12"},{"text":"24"}],
            [{"text":"13"},{"text":"25"}]
        ]})).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 2);
        assert_eq!(v[1]["Player"]["raw"], "Alice");
        assert_eq!(v[1]["2025–26 / Assists"]["typed"]["value"], 13.0);
        assert_eq!(v[0]["2025–26 / Points"]["raw"], "24");
    }
    #[test]
    fn aria_grid_sparse_columns_and_div_grid() {
        for kind in ["aria", "div"] {
            let v=merge(&json!({"kind":kind,"locale":"de-DE","rows":[
                [{"text":"Product","header":true},{"text":"Price","header":true},{"text":"Price","header":true}],
                [{"text":"Coat"},{"text":"12,50 €","column":3}]
            ]})).unwrap();
            assert_eq!(v[0]["Price"]["raw"], Value::Null);
            assert_eq!(v[0]["Price [2]"]["typed"]["amount"], 12.5);
        }
    }
    #[test]
    fn colspan_data_carries_both_columns_and_no_headers_are_positional() {
        let v = merge(&json!({"rows":[[{"text":"23 kg","colspan":2}]]})).unwrap();
        assert_eq!(v[0]["column_1"], v[0]["column_2"]);
        assert_eq!(v[0]["column_1"]["typed"]["unit"], "kg");
    }
}
