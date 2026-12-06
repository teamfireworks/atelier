use crate::panels::properties::values::number;
use rbx_dom_weak::types::UDim;

pub fn format(v: UDim) -> String {
    format!("{}, {}", number::format_f32(v.scale), v.offset)
}

pub fn parse(text: &str) -> Option<UDim> {
    let numbers = number::list(text)?;
    let &[scale, offset] = numbers.as_slice() else {
        return None;
    };

    Some(UDim::new(number::to_f32(scale), number::to_i32(offset)))
}

pub fn components(v: UDim) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("Scale", ree::Value::Number(v.scale.into())),
        ("Offset", ree::Value::Number(v.offset.into())),
    ]
}

pub fn set_component(v: &mut UDim, index: usize, component: &ree::Value) {
    let Some(n) = number::of(component) else {
        return;
    };

    match index {
        0 => v.scale = number::to_f32(n),
        1 => v.offset = number::to_i32(n),
        _ => {}
    }
}
