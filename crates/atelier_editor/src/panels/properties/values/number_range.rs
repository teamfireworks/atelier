use crate::panels::properties::values::number;
use rbx_dom_weak::types::NumberRange;

pub fn format(v: NumberRange) -> String {
    format!(
        "{}, {}",
        number::format_f32(v.min),
        number::format_f32(v.max)
    )
}

pub fn parse(text: &str) -> Option<NumberRange> {
    let numbers = number::list(text)?;
    let (min, max) = match *numbers.as_slice() {
        [value] => (value, value),
        [min, max] => (min, max),
        _ => return None,
    };

    Some(NumberRange::new(number::to_f32(min), number::to_f32(max)))
}

pub fn components(v: NumberRange) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("Min", ree::Value::Number(v.min.into())),
        ("Max", ree::Value::Number(v.max.into())),
    ]
}

pub fn set_component(v: &mut NumberRange, index: usize, component: &ree::Value) {
    let Some(n) = number::of(component).map(number::to_f32) else {
        return;
    };

    match index {
        0 => v.min = n,
        1 => v.max = n,
        _ => {}
    }
}
