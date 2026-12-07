use atelier_session::Session;

pub enum Query {
    Name(String),
}

impl Query {
    pub fn parse(source: &str) -> Option<Self> {
        let source = source.trim();
        (!source.is_empty()).then(|| Self::Name(source.to_lowercase()))
    }

    pub fn matches(&self, session: &Session, id: ree::InstanceId) -> bool {
        match self {
            Self::Name(needle) => session.place.name(id).to_lowercase().contains(needle),
        }
    }
}
