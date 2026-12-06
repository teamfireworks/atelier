use crate::panels::properties::values::{number, vector3};
use rbx_dom_weak::types::{CFrame, Matrix3, Vector3};

const ORIENTATION_PRECISION: f32 = 1000.0;

pub fn format(cframe: CFrame) -> String {
    format!(
        "{{{}}}, {{{}}}",
        vector3::format(cframe.position),
        vector3::format(orientation(cframe.orientation))
    )
}

pub fn parse(cframe: CFrame, text: &str) -> Option<CFrame> {
    let numbers = number::list(text)?;
    let v = vector3::from_f64;

    Some(match *numbers.as_slice() {
        [x, y, z] => CFrame::new(v(x, y, z), cframe.orientation),

        [x, y, z, rx, ry, rz] => CFrame::new(v(x, y, z), matrix(v(rx, ry, rz))),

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
        (
            "Orientation",
            ree::Value::Vector3(orientation(cframe.orientation)),
        ),
    ]
}

pub fn set_component(cframe: &mut CFrame, index: usize, component: &ree::Value) {
    let ree::Value::Vector3(vector) = component else {
        return;
    };

    match index {
        0 => cframe.position = *vector,
        1 => cframe.orientation = matrix(*vector),
        _ => {}
    }
}

fn orientation(rows: Matrix3) -> Vector3 {
    let matrix =
        glam::Mat3::from_cols(to_glam(rows.x), to_glam(rows.y), to_glam(rows.z)).transpose();
    let (y, x, z) = glam::Quat::from_mat3(&matrix).to_euler(glam::EulerRot::YXZ);

    let degrees = |radians: f32| {
        let rounded =
            (radians.to_degrees() * ORIENTATION_PRECISION).round() / ORIENTATION_PRECISION;
        if rounded == 0.0 { 0.0 } else { rounded }
    };

    Vector3::new(degrees(x), degrees(y), degrees(z))
}

fn matrix(orientation: Vector3) -> Matrix3 {
    let rotation = glam::Quat::from_euler(
        glam::EulerRot::YXZ,
        orientation.y.to_radians(),
        orientation.x.to_radians(),
        orientation.z.to_radians(),
    );
    let rows = glam::Mat3::from_quat(rotation).transpose();

    Matrix3::new(
        from_glam(rows.x_axis),
        from_glam(rows.y_axis),
        from_glam(rows.z_axis),
    )
}

fn to_glam(v: Vector3) -> glam::Vec3 {
    glam::Vec3::new(v.x, v.y, v.z)
}

fn from_glam(v: glam::Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
