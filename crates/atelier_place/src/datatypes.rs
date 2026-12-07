use crate::Place;
use rbx_dom_weak::types::{CFrame, NumberRange, Rect, UDim, UDim2, Variant, Vector2, Vector3};
use ree::value::ContentValue;
use std::rc::Rc;

pub mod cframe;
pub mod number;
pub mod number_range;
pub mod rect;
pub mod udim;
pub mod udim2;
pub mod vector2;
pub mod vector3;

pub trait DataType: Sized {
    fn from_value(value: &ree::Value) -> Option<Self>;
    fn into_value(self) -> ree::Value;

    fn get(place: &Place, id: ree::InstanceId, property: &str) -> Option<Self> {
        let name = place.reflection().name_id(property)?;
        Self::from_value(&place.get(id, name)?)
    }

    fn set(self, place: &Place, id: ree::InstanceId, property: &str) -> anyhow::Result<()> {
        let name = place
            .reflection()
            .name_id(property)
            .ok_or_else(|| anyhow::anyhow!("no {property} property"))?;
        place.set(id, name, self.into_value())
    }
}

impl DataType for f64 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Number(self)
    }
}

impl DataType for bool {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Bool(self)
    }
}

impl DataType for String {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::String(s) => Some(s.to_str_lossy().to_string()),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::String(self.as_str().into())
    }
}

impl DataType for Vector3 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Vector3(v) => Some(*v),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Vector3(self)
    }
}

impl DataType for rbx_dom_weak::types::Color3 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Color3(c) => Some(*c),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Color3(self)
    }
}

impl DataType for CFrame {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Dom(variant) => match &**variant {
                Variant::CFrame(cf) => Some(*cf),
                _ => None,
            },
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Dom(Variant::CFrame(self).into())
    }
}

pub fn format(value: &ree::Value) -> Option<String> {
    match value {
        ree::Value::Number(n) => Some(number::format(*n)),
        ree::Value::String(s) => Some(s.to_str_lossy().to_string()),
        ree::Value::Content(content) => match &**content {
            ContentValue::None => Some(String::new()),
            ContentValue::Uri(uri) => Some(uri.to_str_lossy().to_string()),
            _ => None,
        },
        _ => Compound::of(value).map(Compound::format),
    }
}

pub fn parse(like: &ree::Value, text: &str) -> Option<ree::Value> {
    match like {
        ree::Value::Number(_) => number::parse(text).map(ree::Value::Number),
        ree::Value::String(_) => Some(ree::Value::String(text.into())),
        ree::Value::Content(_) => Some(ree::Value::Content(Rc::new(match text.trim() {
            "" => ContentValue::None,
            uri => ContentValue::Uri(uri.into()),
        }))),
        _ => Compound::of(like)?.parse(text).map(Compound::into_value),
    }
}

pub fn components(value: &ree::Value) -> Vec<(&'static str, ree::Value)> {
    Compound::of(value)
        .map(Compound::components)
        .unwrap_or_default()
}

pub fn set_component(value: &mut ree::Value, index: usize, component: &ree::Value) {
    let Some(mut compound) = Compound::of(value) else {
        return;
    };

    compound.set_component(index, component);
    *value = compound.into_value();
}

pub fn summary(value: &ree::Value) -> String {
    match value {
        ree::Value::Nil | ree::Value::NoInstance => "Empty".to_owned(),
        ree::Value::NumberSequence(sequence) => {
            let values = sequence.keypoints.iter().map(|keypoint| keypoint.value);
            match (values.clone().reduce(f32::min), values.reduce(f32::max)) {
                (Some(min), Some(max)) if min == max => number::format_f32(min),
                (Some(min), Some(max)) => {
                    format!("{} – {}", number::format_f32(min), number::format_f32(max))
                }
                _ => "Empty".to_owned(),
            }
        }
        ree::Value::ColorSequence(sequence) => {
            format!("{} keypoints", sequence.keypoints.len())
        }
        ree::Value::Font(font) => font.family.to_str_lossy().to_string(),
        ree::Value::Content(_) => "Object".to_owned(),
        ree::Value::Dom(variant) => format!("{:?}", variant.ty()),
        other => format!("{other:?}"),
    }
}

pub fn key(value: &ree::Value) -> String {
    format(value).unwrap_or_else(|| format!("{value:?}"))
}

#[derive(Clone, Copy)]
enum Compound {
    Vector2(Vector2),
    Vector3(Vector3),
    UDim(UDim),
    UDim2(UDim2),
    Rect(Rect),
    NumberRange(NumberRange),
    CFrame(CFrame),
}

impl Compound {
    fn of(value: &ree::Value) -> Option<Self> {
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

    fn into_value(self) -> ree::Value {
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

    fn format(self) -> String {
        match self {
            Self::Vector2(v) => vector2::format(v),
            Self::Vector3(v) => vector3::format(v),
            Self::UDim(v) => udim::format(v),
            Self::UDim2(v) => udim2::format(v),
            Self::Rect(v) => rect::format(v),
            Self::NumberRange(v) => number_range::format(v),
            Self::CFrame(v) => cframe::format(v),
        }
    }

    fn parse(self, text: &str) -> Option<Self> {
        match self {
            Self::Vector2(_) => vector2::parse(text).map(Self::Vector2),
            Self::Vector3(_) => vector3::parse(text).map(Self::Vector3),
            Self::UDim(_) => udim::parse(text).map(Self::UDim),
            Self::UDim2(_) => udim2::parse(text).map(Self::UDim2),
            Self::Rect(_) => rect::parse(text).map(Self::Rect),
            Self::NumberRange(_) => number_range::parse(text).map(Self::NumberRange),
            Self::CFrame(v) => cframe::parse(v, text).map(Self::CFrame),
        }
    }

    fn components(self) -> Vec<(&'static str, ree::Value)> {
        match self {
            Self::Vector2(v) => vector2::components(v),
            Self::Vector3(v) => vector3::components(v),
            Self::UDim(v) => udim::components(v),
            Self::UDim2(v) => udim2::components(v),
            Self::Rect(v) => rect::components(v),
            Self::NumberRange(v) => number_range::components(v),
            Self::CFrame(v) => cframe::components(v),
        }
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        match self {
            Self::Vector2(v) => vector2::set_component(v, index, component),
            Self::Vector3(v) => vector3::set_component(v, index, component),
            Self::UDim(v) => udim::set_component(v, index, component),
            Self::UDim2(v) => udim2::set_component(v, index, component),
            Self::Rect(v) => rect::set_component(v, index, component),
            Self::NumberRange(v) => number_range::set_component(v, index, component),
            Self::CFrame(v) => cframe::set_component(v, index, component),
        }
    }
}
