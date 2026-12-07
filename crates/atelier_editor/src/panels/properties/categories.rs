use atelier_place::datatypes;
use atelier_session::Session;
use std::collections::HashSet;

pub struct Category {
    pub name: String,
    pub properties: Vec<Property>,
}

pub struct Property {
    pub label: String,
    pub name: ree::NameId,
    pub value: ree::Value,
    pub mixed: bool,
    pub read_only: bool,
    pub instance_class: Option<Box<str>>,
}

pub fn categorize(session: &Session, ids: &[ree::InstanceId], search: &str) -> Vec<Category> {
    let Some((&first, rest)) = ids.split_first() else {
        return Vec::new();
    };

    let others: Vec<Vec<(String, Property)>> =
        rest.iter().map(|&id| collect(session, id)).collect();
    let search = search.to_lowercase();
    let mut categories: Vec<Category> = Vec::new();

    'properties: for (category, mut property) in collect(session, first) {
        if !property.label.to_lowercase().contains(&search) {
            continue;
        }

        let key = datatypes::key(&property.value);
        for other in &others {
            let Some((_, other)) = other.iter().find(|(_, other)| other.name == property.name)
            else {
                continue 'properties;
            };

            property.read_only |= other.read_only;
            property.mixed |= datatypes::key(&other.value) != key;
        }

        let index = match categories.iter().position(|other| other.name == category) {
            Some(index) => index,
            None => {
                categories.push(Category {
                    name: category,
                    properties: Vec::new(),
                });
                categories.len() - 1
            }
        };

        categories[index].properties.push(property);
    }

    for category in &mut categories {
        category
            .properties
            .sort_by(|lhs, rhs| lhs.label.cmp(&rhs.label));
    }

    categories
}

fn collect(session: &Session, id: ree::InstanceId) -> Vec<(String, Property)> {
    let reflection = session.place.reflection();
    let mut properties = Vec::new();
    let mut seen = HashSet::new();

    for class in reflection.class_chain(session.place.class_id(id)) {
        for info in reflection.own_properties(class) {
            if !seen.insert(info.name) || info.is_deprecated() || !info.permits.allows("Read") {
                continue;
            }

            let Some(category) = info.category() else {
                continue;
            };

            let instance_class =
                (info.script_type == ree::reflection::ScriptType::Instance).then(|| {
                    info.instance_type
                        .clone()
                        .unwrap_or_else(|| "Instance".into())
                });

            let value = match session.place.get(id, info.name) {
                Some(value) => value,
                None if instance_class.is_some() => ree::Value::Nil,
                None => continue,
            };

            properties.push((
                category.to_owned(),
                Property {
                    label: reflection.name(info.name).to_owned(),
                    name: info.name,
                    value,
                    mixed: false,
                    read_only: info.read_only || !info.permits.allows("Write"),
                    instance_class,
                },
            ));
        }
    }

    properties
}
