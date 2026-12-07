use crate::{
    compound::{Compound as _, CompoundValue},
    number::Number as _,
};
use ree::value::ContentValue;
use std::rc::Rc;

pub trait ValueExt: Sized {
    fn format(&self) -> Option<String>;
    fn parse_like(&self, text: &str) -> Option<Self>;
    fn components(&self) -> Vec<(&'static str, ree::Value)>;
    fn set_component(&mut self, index: usize, component: &ree::Value);
    fn summary(&self) -> String;
    fn same_as(&self, other: &Self) -> bool;
}

impl ValueExt for ree::Value {
    fn format(&self) -> Option<String> {
        match self {
            Self::Number(n) => Some(n.format()),
            Self::String(s) => Some(s.to_str_lossy().to_string()),
            Self::Content(content) => match &**content {
                ContentValue::None => Some(String::new()),
                ContentValue::Uri(uri) => Some(uri.to_str_lossy().to_string()),
                _ => None,
            },
            _ => CompoundValue::of(self).map(|compound| compound.format()),
        }
    }

    fn parse_like(&self, text: &str) -> Option<Self> {
        match self {
            Self::Number(_) => f64::parse(text).map(Self::Number),
            Self::String(_) => Some(Self::String(text.into())),
            Self::Content(_) => Some(Self::Content(Rc::new(match text.trim() {
                "" => ContentValue::None,
                uri => ContentValue::Uri(uri.into()),
            }))),
            _ => CompoundValue::of(self)?
                .parse(text)
                .map(CompoundValue::into_value),
        }
    }

    fn components(&self) -> Vec<(&'static str, ree::Value)> {
        CompoundValue::of(self)
            .map(|compound| compound.components())
            .unwrap_or_default()
    }

    fn set_component(&mut self, index: usize, component: &ree::Value) {
        let Some(mut compound) = CompoundValue::of(self) else {
            return;
        };

        compound.set_component(index, component);
        *self = compound.into_value();
    }

    fn summary(&self) -> String {
        match self {
            Self::Nil | Self::NoInstance => "Empty".to_owned(),
            Self::NumberSequence(sequence) => {
                let values = sequence.keypoints.iter().map(|keypoint| keypoint.value);
                match (values.clone().reduce(f32::min), values.reduce(f32::max)) {
                    (Some(min), Some(max)) if min == max => min.format(),
                    (Some(min), Some(max)) => format!("{} → {}", min.format(), max.format()),
                    _ => "Empty".to_owned(),
                }
            }
            Self::ColorSequence(sequence) => {
                format!("{} keypoints", sequence.keypoints.len())
            }
            Self::Font(font) => font.family.to_str_lossy().to_string(),
            Self::Content(_) => "Object".to_owned(),
            Self::Dom(variant) => format!("{:?}", variant.ty()),
            other => format!("{other:?}"),
        }
    }

    fn same_as(&self, other: &Self) -> bool {
        let key = |value: &Self| value.format().unwrap_or_else(|| format!("{value:?}"));
        key(self) == key(other)
    }
}
