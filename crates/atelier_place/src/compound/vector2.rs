use crate::{
    compound::Compound,
    data_type::DataType as _,
    number::{Narrow as _, Number as _, Numbers},
};
use rbx_dom_weak::types::Vector2;

impl Compound for Vector2 {
    fn format(&self) -> String {
        format!("{}, {}", self.x.format(), self.y.format())
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let &[x, y] = numbers.as_slice() else {
            return None;
        };

        Some(Self::new(x.to_f32(), y.to_f32()))
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        vec![
            ("X", ree::Value::Number(self.x.into())),
            ("Y", ree::Value::Number(self.y.into())),
        ]
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let Some(n) = f64::from_value(component).map(|n| n.to_f32()) else {
            return;
        };

        match index {
            0 => self.x = n,
            1 => self.y = n,
            _ => {}
        }
    }
}
