use super::{Explorer, query::Query};
use crate::panels::explorer::nodes::sorted_children;
use atelier_place::DomVersion;
use atelier_session::Session;

pub struct Search {
    source: String,
    dom_version: DomVersion,
    pub roots: Vec<ree::InstanceId>,
    pub matches: Vec<ree::InstanceId>,
    pub matched: std::collections::HashSet<ree::InstanceId>,
    pub children: std::collections::HashMap<ree::InstanceId, Vec<ree::InstanceId>>,
}

impl Search {
    pub fn new(session: &Session, source: &str) -> Option<Self> {
        let query = Query::parse(source)?;
        let mut search = Self {
            source: source.to_owned(),
            dom_version: session.place.dom_version(),
            roots: Vec::new(),
            matches: Vec::new(),
            matched: Default::default(),
            children: Default::default(),
        };

        search.roots = session
            .place
            .children(session.place.world().game)
            .into_iter()
            .filter(|&id| search.visit(session, &query, id))
            .collect();

        Some(search)
    }

    pub fn is_stale(&self, session: &Session, source: &str) -> bool {
        self.source != source || self.dom_version != session.place.dom_version()
    }

    fn visit(&mut self, session: &Session, query: &Query, id: ree::InstanceId) -> bool {
        let matched = query.matches(session, id);
        if matched {
            self.matches.push(id);
            self.matched.insert(id);
        }

        let children: Vec<_> = sorted_children(session, id)
            .into_iter()
            .filter(|&child| self.visit(session, query, child))
            .collect();

        let visible = matched || !children.is_empty();
        if visible {
            self.children.insert(id, children);
        }

        visible
    }
}
