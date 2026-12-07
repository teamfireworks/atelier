use crate::{
    compound::Compound,
    data_type::DataType as _,
    number::{Narrow as _, Number as _, Numbers},
};
use rbx_dom_weak::types::UDim;

impl Compound for UDim {
    fn format(&self) -> String {
        format!("{}, {}", self.scale.format(), self.offset)
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let &[scale, offset] = numbers.as_slice() else {
            return None;
        };

        Some(Self::new(scale.to_f32(), offset.to_i32()))
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        vec![
            ("Scale", ree::Value::Number(self.scale.into())),
            ("Offset", ree::Value::Number(self.offset.into())),
        ]
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let Some(n) = f64::from_value(component) else {
            return;
        };

        match index {
            0 => self.scale = n.to_f32(),
            1 => self.offset = n.to_i32(),
            _ => {}
        }
    }
}
