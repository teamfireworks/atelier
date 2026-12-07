use atelier_place::Place;

pub enum Query {
    Name(String),
}

impl Query {
    pub fn parse(source: &str) -> Option<Self> {
        let source = source.trim();
        (!source.is_empty()).then(|| Self::Name(source.to_lowercase()))
    }

    pub fn matches(&self, place: &Place, id: ree::InstanceId) -> bool {
        match self {
            Self::Name(needle) => place.name(id).to_lowercase().contains(needle),
        }
    }
}
