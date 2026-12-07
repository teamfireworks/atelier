use crate::{
    compound::Compound,
    number::{Narrow as _, Numbers},
};
use rbx_dom_weak::types::{CFrame, Matrix3, Vector3};
use ree::world::frame;

pub trait CFrameExt: Sized {
    fn to_affine(&self) -> glam::Affine3A;
    fn from_affine(affine: &glam::Affine3A) -> Self;
    fn orientation_degrees(&self) -> Vector3;
    fn from_orientation_degrees(position: Vector3, degrees: Vector3) -> Self;
}

impl CFrameExt for CFrame {
    fn to_affine(&self) -> glam::Affine3A {
        frame::to_affine(self)
    }

    fn from_affine(affine: &glam::Affine3A) -> Self {
        frame::from_affine(affine)
    }

    fn orientation_degrees(&self) -> Vector3 {
        let matrix = glam::Mat3::from(self.to_affine().matrix3);
        let degrees = frame::part_degrees(frame::orientation(&matrix));
        Vector3::new(degrees.x, degrees.y, degrees.z)
    }

    fn from_orientation_degrees(position: Vector3, degrees: Vector3) -> Self {
        Self::from_affine(&glam::Affine3A::from_mat3_translation(
            frame::from_orientation(glam::Vec3::new(degrees.x, degrees.y, degrees.z)),
            glam::Vec3::new(position.x, position.y, position.z),
        ))
    }
}

impl Compound for CFrame {
    fn format(&self) -> String {
        format!(
            "{{{}}}, {{{}}}",
            self.position.format(),
            self.orientation_degrees().format()
        )
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let v = |x: f64, y: f64, z: f64| Vector3::new(x.to_f32(), y.to_f32(), z.to_f32());

        Some(match *numbers.as_slice() {
            [x, y, z] => Self::new(v(x, y, z), self.orientation),

            [x, y, z, rx, ry, rz] => Self::from_orientation_degrees(v(x, y, z), v(rx, ry, rz)),

            [x, y, z, r00, r01, r02, r10, r11, r12, r20, r21, r22] => Self::new(
                v(x, y, z),
                Matrix3::new(v(r00, r01, r02), v(r10, r11, r12), v(r20, r21, r22)),
            ),

            _ => return None,
        })
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        vec![
            ("Position", ree::Value::Vector3(self.position)),
            (
                "Orientation",
                ree::Value::Vector3(self.orientation_degrees()),
            ),
        ]
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let ree::Value::Vector3(vector) = component else {
            return;
        };

        match index {
            0 => self.position = *vector,
            1 => *self = Self::from_orientation_degrees(self.position, *vector),
            _ => {}
        }
    }
}
