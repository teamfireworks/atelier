use crate::datatypes::{number, vector3};
use rbx_dom_weak::types::{CFrame, Matrix3, Vector3};
use ree::world::frame;

pub fn format(cframe: CFrame) -> String {
    format!(
        "{{{}}}, {{{}}}",
        vector3::format(cframe.position),
        vector3::format(orientation(&cframe))
    )
}

pub fn parse(cframe: CFrame, text: &str) -> Option<CFrame> {
    let numbers = number::list(text)?;
    let v = vector3::from_f64;

    Some(match *numbers.as_slice() {
        [x, y, z] => CFrame::new(v(x, y, z), cframe.orientation),

        [x, y, z, rx, ry, rz] => with_orientation(v(x, y, z), v(rx, ry, rz)),

        [x, y, z, r00, r01, r02, r10, r11, r12, r20, r21, r22] => CFrame::new(
            v(x, y, z),
            Matrix3::new(v(r00, r01, r02), v(r10, r11, r12), v(r20, r21, r22)),
        ),

        _ => return None,
    })
}

pub fn components(cframe: CFrame) -> Vec<(&'static str, ree::Value)> {
    vec![
        ("Position", ree::Value::Vector3(cframe.position)),
        ("Orientation", ree::Value::Vector3(orientation(&cframe))),
    ]
}

pub fn set_component(cframe: &mut CFrame, index: usize, component: &ree::Value) {
    let ree::Value::Vector3(vector) = component else {
        return;
    };

    match index {
        0 => cframe.position = *vector,
        1 => *cframe = with_orientation(cframe.position, *vector),
        _ => {}
    }
}

fn orientation(cframe: &CFrame) -> Vector3 {
    let matrix = glam::Mat3::from(frame::to_affine(cframe).matrix3);
    let degrees = frame::part_degrees(frame::orientation(&matrix));
    Vector3::new(degrees.x, degrees.y, degrees.z)
}

fn with_orientation(position: Vector3, degrees: Vector3) -> CFrame {
    frame::from_affine(&glam::Affine3A::from_mat3_translation(
        frame::from_orientation(glam::Vec3::new(degrees.x, degrees.y, degrees.z)),
        glam::Vec3::new(position.x, position.y, position.z),
    ))
}

pub fn to_affine(cframe: &CFrame) -> glam::Affine3A {
    frame::to_affine(cframe)
}

pub fn from_affine(affine: &glam::Affine3A) -> CFrame {
    frame::from_affine(affine)
}
