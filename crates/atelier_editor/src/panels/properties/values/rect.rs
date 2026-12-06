use crate::panels::properties::values::{number, vector2};
use rbx_dom_weak::types::{Rect, Vector2};

pub fn format(v: Rect) -> String {
    format!(
        "{{{}}}, {{{}}}",
        vector2::format(v.min),
        vector2::format(v.max)
    )
}

pub fn parse(text: &str) -> Option<Rect> {
    let numbers = number::list(text)?;
    let &[min_x, min_y, max_x, max_y] = numbers.as_slice() else {
        return None;
    };

    Some(Rect::new(
        Vector2::new(number::to_f32(min_x), number::to_f32(min_y)),
        Vector2::new(number::to_f32(max_x), number::to_f32(max_y)),
    ))
}

pub fn components(v: Rect) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("Min", ree::Value::Vector2(v.min)),
        ("Max", ree::Value::Vector2(v.max)),
    ]
}

pub fn set_component(v: &mut Rect, index: usize, component: &ree::Value) {
    let ree::Value::Vector2(vector) = component else {
        return;
    };

    match index {
        0 => v.min = *vector,
        1 => v.max = *vector,
        _ => {}
    }
}
