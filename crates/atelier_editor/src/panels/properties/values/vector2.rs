use crate::panels::properties::values::number;
use rbx_dom_weak::types::Vector2;

pub fn format(v: Vector2) -> String {
    format!("{}, {}", number::format_f32(v.x), number::format_f32(v.y))
}

pub fn parse(text: &str) -> Option<Vector2> {
    let numbers = number::list(text)?;
    let &[x, y] = numbers.as_slice() else {
        return None;
    };

    Some(Vector2::new(number::to_f32(x), number::to_f32(y)))
}

pub fn components(v: Vector2) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("X", ree::Value::Number(v.x.into())),
        ("Y", ree::Value::Number(v.y.into())),
    ]
}

pub fn set_component(v: &mut Vector2, index: usize, component: &ree::Value) {
    let Some(n) = number::of(component).map(number::to_f32) else {
        return;
    };

    match index {
        0 => v.x = n,
        1 => v.y = n,
        _ => {}
    }
}
