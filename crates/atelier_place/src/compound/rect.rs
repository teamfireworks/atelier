use crate::{
    compound::Compound,
    number::{Narrow as _, Numbers},
};
use rbx_dom_weak::types::{Rect, Vector2};

impl Compound for Rect {
    fn format(&self) -> String {
        format!("{{{}}}, {{{}}}", self.min.format(), self.max.format())
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let &[min_x, min_y, max_x, max_y] = numbers.as_slice() else {
            return None;
        };

        Some(Self::new(
            Vector2::new(min_x.to_f32(), min_y.to_f32()),
            Vector2::new(max_x.to_f32(), max_y.to_f32()),
        ))
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        vec![
            ("Min", ree::Value::Vector2(self.min)),
            ("Max", ree::Value::Vector2(self.max)),
        ]
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let ree::Value::Vector2(vector) = component else {
            return;
        };

        match index {
            0 => self.min = *vector,
            1 => self.max = *vector,
            _ => {}
        }
    }
}
