//! Shared bounded typography for native operator annotations.
pub(super) fn width(text: &str, size: f64) -> f64 {
    text.chars().map(|c| match c {
        'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | ' ' => 0.35,
        'W' | 'M' | 'm' | 'w' | '@' | '%' => 1.0,
            c if c.is_ascii_uppercase() => 0.85,
        c if !c.is_ascii() => 1.0,
        _ => 0.68,
    } * size).sum()
}
pub(super) fn wrap(text: &str, available: f64, size: f64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && width(&format!("{line} {word}"), size) > available {
            lines.push(std::mem::take(&mut line));
        }
        for ch in word.chars() {
            if width(&format!("{line}{ch}"), size) > available && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            line.push(ch);
        }
        line.push(' ');
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.into_iter().map(|s| s.trim().to_owned()).collect()
}
