fn first_sentence(text: &str) -> &str {
    for (i, &byte) in text.as_bytes().iter().enumerate() {
        if byte == b'.' || byte == b'!' || byte == b'?' {
            return text[..i].trim();
        }
    }
    text.trim()
}

fn middle(values: &[i32]) -> &[i32] {
    if values.len() < 3 {
        &[]
    } else {
        &values[1..values.len() - 1]
    }
}
