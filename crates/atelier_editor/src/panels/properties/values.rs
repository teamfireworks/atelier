use rbx_dom_weak::types::{CFrame, NumberRange, Rect, UDim, UDim2, Variant, Vector2, Vector3};

pub mod cframe;
pub mod editor;
pub mod number;
pub mod number_range;
pub mod rect;
pub mod udim;
pub mod udim2;
pub mod vector2;
pub mod vector3;

pub fn format(value: &ree::Value) -> Option<String> {
    match value {
        ree::Value::Number(n) => Some(number::format(*n)),
        ree::Value::String(s) => Some(s.to_str_lossy().to_string()),
        _ => Compound::of(value).map(Compound::format),
    }
}

pub fn parse(like: &ree::Value, text: &str) -> Option<ree::Value> {
    match like {
        ree::Value::Number(_) => number::parse(text).map(ree::Value::Number),
        ree::Value::String(_) => Some(ree::Value::String(text.into())),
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
            ree::Value::Dom(variant) => match &**variant {
                Variant::UDim2(v) => Self::UDim2(*v),
                Variant::Rect(v) => Self::Rect(*v),
                Variant::NumberRange(v) => Self::NumberRange(*v),
                Variant::CFrame(v) => Self::CFrame(*v),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn into_value(self) -> ree::Value {
        let dom = |variant: Variant| ree::Value::Dom(variant.into());

        match self {
            Self::Vector2(v) => ree::Value::Vector2(v),
            Self::Vector3(v) => ree::Value::Vector3(v),
            Self::UDim(v) => ree::Value::UDim(v),
            Self::UDim2(v) => dom(Variant::UDim2(v)),
            Self::Rect(v) => dom(Variant::Rect(v)),
            Self::NumberRange(v) => dom(Variant::NumberRange(v)),
            Self::CFrame(v) => dom(Variant::CFrame(v)),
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
