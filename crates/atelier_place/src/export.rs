use crate::Place;
use std::collections::HashMap;

type Copies = HashMap<ree::InstanceId, rbx_dom_weak::types::Ref>;

impl Place {
    pub fn to_weak_dom(&self) -> rbx_dom_weak::WeakDom {
        let mut weak = rbx_dom_weak::WeakDom::new(rbx_dom_weak::InstanceBuilder::new("DataModel"));
        let copies = self.copy_tree(&mut weak, self.world().game);

        let dom = self.dom();
        let reflection = self.reflection();
        let resolve = |other: ree::InstanceId| copies.get(&other).copied();
        let mut schemas = HashMap::new();

        for (&id, &copy) in &copies {
            let Some(target) = weak.get_by_ref_mut(copy) else {
                continue;
            };

            let class = dom.class_of(id);
            let schema = schemas.entry(class).or_insert_with(|| {
                ree::record::encode::serialized_properties(&reflection.class(class).name)
                    .into_iter()
                    .filter(|(property, _)| *property != "Name")
                    .filter_map(|(property, data_type)| {
                        Some((reflection.name_id(&property)?, property, data_type))
                    })
                    .collect::<Vec<_>>()
            });

            for (name, property, data_type) in schema.iter() {
                let Some(value) = dom.raw_get(id, *name) else {
                    continue;
                };

                if let Some(variant) =
                    ree::record::encode::to_variant(self.engine(), value, *data_type, &resolve)
                {
                    target.properties.insert(property.as_ref().into(), variant);
                }
            }

            if let Some(unmodeled) = &dom.at(id).cold().unmodeled {
                for (name, variant) in unmodeled.iter() {
                    target.properties.insert(name.into(), variant);
                }
            }
        }

        weak
    }

    fn copy_tree(&self, weak: &mut rbx_dom_weak::WeakDom, root: ree::InstanceId) -> Copies {
        let dom = self.dom();
        let reflection = self.reflection();
        let mut copies = HashMap::new();
        let mut stack: Vec<_> = dom
            .children_of(root)
            .iter()
            .rev()
            .map(|&id| (id, weak.root_ref()))
            .collect();

        while let Some((id, parent)) = stack.pop() {
            let Some(node) = dom.get(id) else {
                continue;
            };

            let copy = weak.insert(
                parent,
                rbx_dom_weak::InstanceBuilder::new(&*reflection.class(node.class).name)
                    .with_name(node.name.to_str_lossy()),
            );

            copies.insert(id, copy);
            stack.extend(node.children.iter().rev().map(|&child| (child, copy)));
        }

        copies
    }
}
