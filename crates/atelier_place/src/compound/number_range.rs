use crate::{
    compound::Compound,
    data_type::DataType as _,
    number::{Narrow as _, Number as _, Numbers},
};
use rbx_dom_weak::types::NumberRange;

impl Compound for NumberRange {
    fn format(&self) -> String {
        format!("{}, {}", self.min.format(), self.max.format())
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let (min, max) = match *numbers.as_slice() {
            [value] => (value, value),
            [min, max] => (min, max),
            _ => return None,
        };

        Some(Self::new(min.to_f32(), max.to_f32()))
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        vec![
            ("Min", ree::Value::Number(self.min.into())),
            ("Max", ree::Value::Number(self.max.into())),
        ]
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let Some(n) = f64::from_value(component).map(|n| n.to_f32()) else {
            return;
        };

        match index {
            0 => self.min = n,
            1 => self.max = n,
            _ => {}
        }
    }
}
