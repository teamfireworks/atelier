pub fn format(n: f64) -> String {
    let n = if n == 0.0 { 0.0 } else { n };
    let narrow = to_f32(n);

    if f64::from(narrow) == n {
        narrow.to_string()
    } else {
        n.to_string()
    }
}

pub fn format_f32(n: f32) -> String {
    format(f64::from(n))
}

pub fn parse(text: &str) -> Option<f64> {
    text.trim().parse().ok()
}

pub fn of(value: &ree::Value) -> Option<f64> {
    match value {
        ree::Value::Number(n) => Some(*n),
        _ => None,
    }
}

pub fn list(text: &str) -> Option<Vec<f64>> {
    text.split(',')
        .map(|part| parse(part.trim().trim_matches(['{', '}'])))
        .collect()
}

#[expect(clippy::cast_possible_truncation)]
pub fn to_f32(n: f64) -> f32 {
    n as f32
}

#[expect(clippy::cast_possible_truncation)]
pub fn to_i32(n: f64) -> i32 {
    n.round() as i32
}
