fn ident(name: &str) -> Result<&str, String> {
    let ok = !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !name.starts_with(|c: char| c.is_ascii_digit());
    if ok { Ok(name) } else { Err(format!("invalid identifier: {name:?}")) }
}

pub fn build_select(
    table: &str,
    columns: &[&str],
    filters: &[(&str, &str)],
    limit: Option<u32>,
) -> Result<(String, Vec<String>), String> {
    let columns = if columns.is_empty() {
        "*".to_string()
    } else {
        columns.iter().copied().map(ident).collect::<Result<Vec<_>, _>>()?.join(", ")
    };
    let mut sql = format!("SELECT {columns} FROM {}", ident(table)?);
    let mut params = Vec::new();
    for (n, (column, value)) in filters.iter().enumerate() {
        sql += if n == 0 { " WHERE " } else { " AND " };
        sql += &format!("{} = ?{}", ident(column)?, n + 1);
        params.push(value.to_string());
    }
    if let Some(n) = limit {
        sql += &format!(" LIMIT {n}");
    }
    Ok((sql, params))
}