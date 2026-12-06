use crate::panels::properties::values::{number, udim};
use rbx_dom_weak::types::{UDim, UDim2};

pub fn format(v: UDim2) -> String {
    format!("{{{}}}, {{{}}}", udim::format(v.x), udim::format(v.y))
}

pub fn parse(text: &str) -> Option<UDim2> {
    let numbers = number::list(text)?;
    let &[x_scale, x_offset, y_scale, y_offset] = numbers.as_slice() else {
        return None;
    };

    Some(UDim2::new(
        UDim::new(number::to_f32(x_scale), number::to_i32(x_offset)),
        UDim::new(number::to_f32(y_scale), number::to_i32(y_offset)),
    ))
}

pub fn components(v: UDim2) -> Vec<(&'static str, ree::Value)> {
    vec![("X", ree::Value::UDim(v.x)), ("Y", ree::Value::UDim(v.y))]
}

pub fn set_component(v: &mut UDim2, index: usize, component: &ree::Value) {
    let ree::Value::UDim(udim) = component else {
        return;
    };

    match index {
        0 => v.x = *udim,
        1 => v.y = *udim,
        _ => {}
    }
}
