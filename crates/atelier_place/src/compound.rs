pub mod cframe;
mod number_range;
mod rect;
mod udim;
mod udim2;
mod vector2;
mod vector3;

use rbx_dom_weak::types::{CFrame, NumberRange, Rect, UDim, UDim2, Variant, Vector2, Vector3};

pub trait Compound: Sized {
    fn format(&self) -> String;
    fn parse(&self, text: &str) -> Option<Self>;
    fn components(&self) -> Vec<(&'static str, ree::Value)>;
    fn set_component(&mut self, index: usize, component: &ree::Value);
}

#[derive(Clone, Copy)]
pub enum CompoundValue {
    Vector2(Vector2),
    Vector3(Vector3),
    UDim(UDim),
    UDim2(UDim2),
    Rect(Rect),
    NumberRange(NumberRange),
    CFrame(CFrame),
}

impl CompoundValue {
    pub fn of(value: &ree::Value) -> Option<Self> {
        Some(match value {
            ree::Value::Vector2(v) => Self::Vector2(*v),
            ree::Value::Vector3(v) => Self::Vector3(*v),
            ree::Value::UDim(v) => Self::UDim(*v),
            ree::Value::UDim2(v) => Self::UDim2(*v),
            ree::Value::Rect(v) => Self::Rect(*v),
            ree::Value::NumberRange(v) => Self::NumberRange(*v),
            ree::Value::Dom(variant) => match &**variant {
                Variant::CFrame(v) => Self::CFrame(*v),
                _ => return None,
            },
            _ => return None,
        })
    }

    pub fn into_value(self) -> ree::Value {
        match self {
            Self::Vector2(v) => ree::Value::Vector2(v),
            Self::Vector3(v) => ree::Value::Vector3(v),
            Self::UDim(v) => ree::Value::UDim(v),
            Self::UDim2(v) => ree::Value::UDim2(v),
            Self::Rect(v) => ree::Value::Rect(v),
            Self::NumberRange(v) => ree::Value::NumberRange(v),
            Self::CFrame(v) => ree::Value::Dom(Variant::CFrame(v).into()),
        }
    }
}

impl Compound for CompoundValue {
    fn format(&self) -> String {
        match self {
            Self::Vector2(v) => v.format(),
            Self::Vector3(v) => v.format(),
            Self::UDim(v) => v.format(),
            Self::UDim2(v) => v.format(),
            Self::Rect(v) => v.format(),
            Self::NumberRange(v) => v.format(),
            Self::CFrame(v) => v.format(),
        }
    }

    fn parse(&self, text: &str) -> Option<Self> {
        match self {
            Self::Vector2(v) => v.parse(text).map(Self::Vector2),
            Self::Vector3(v) => v.parse(text).map(Self::Vector3),
            Self::UDim(v) => v.parse(text).map(Self::UDim),
            Self::UDim2(v) => v.parse(text).map(Self::UDim2),
            Self::Rect(v) => v.parse(text).map(Self::Rect),
            Self::NumberRange(v) => v.parse(text).map(Self::NumberRange),
            Self::CFrame(v) => v.parse(text).map(Self::CFrame),
        }
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        match self {
            Self::Vector2(v) => v.components(),
            Self::Vector3(v) => v.components(),
            Self::UDim(v) => v.components(),
            Self::UDim2(v) => v.components(),
            Self::Rect(v) => v.components(),
            Self::NumberRange(v) => v.components(),
            Self::CFrame(v) => v.components(),
        }
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        match self {
            Self::Vector2(v) => v.set_component(index, component),
            Self::Vector3(v) => v.set_component(index, component),
            Self::UDim(v) => v.set_component(index, component),
            Self::UDim2(v) => v.set_component(index, component),
            Self::Rect(v) => v.set_component(index, component),
            Self::NumberRange(v) => v.set_component(index, component),
            Self::CFrame(v) => v.set_component(index, component),
        }
    }
}
