use crate::panels::properties::values::number;
use rbx_dom_weak::types::Vector3;

pub fn format(v: Vector3) -> String {
    format!(
        "{}, {}, {}",
        number::format_f32(v.x),
        number::format_f32(v.y),
        number::format_f32(v.z)
    )
}

pub fn parse(text: &str) -> Option<Vector3> {
    let numbers = number::list(text)?;
    let &[x, y, z] = numbers.as_slice() else {
        return None;
    };

    Some(from_f64(x, y, z))
}

pub fn from_f64(x: f64, y: f64, z: f64) -> Vector3 {
    Vector3::new(number::to_f32(x), number::to_f32(y), number::to_f32(z))
}

pub fn components(v: Vector3) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("X", ree::Value::Number(v.x.into())),
        ("Y", ree::Value::Number(v.y.into())),
        ("Z", ree::Value::Number(v.z.into())),
    ]
}

pub fn set_component(v: &mut Vector3, index: usize, component: &ree::Value) {
    let Some(n) = number::of(component).map(number::to_f32) else {
        return;
    };

    match index {
        0 => v.x = n,
        1 => v.y = n,
        2 => v.z = n,
        _ => {}
    }
}
