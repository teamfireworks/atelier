use rbx_dom_weak::types::{CFrame, Matrix3, Vector3};

pub fn to_glam(cframe: CFrame) -> (glam::Vec3, glam::Mat3) {
    let vec = |v: Vector3| glam::vec3(v.x, v.y, v.z);
    let rows = cframe.orientation;
    let rotation = glam::Mat3::from_cols(vec(rows.x), vec(rows.y), vec(rows.z)).transpose();

    (vec(cframe.position), rotation)
}

pub fn cframe(position: [f32; 3], rows: [[f32; 3]; 3]) -> CFrame {
    let vec = |[x, y, z]: [f32; 3]| Vector3::new(x, y, z);

    CFrame::new(
        vec(position),
        Matrix3::new(vec(rows[0]), vec(rows[1]), vec(rows[2])),
    )
}
