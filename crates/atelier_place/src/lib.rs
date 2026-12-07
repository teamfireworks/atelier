pub mod command;
pub mod compound;
pub mod data_type;
mod export;
pub mod history;
pub mod number;
pub mod session;
pub mod value;
pub mod version;

use crate::{data_type::DataType, version::DomVersion};
use std::{
    cell::{Ref, RefMut},
    path::Path,
};

pub struct Place {
    emulator: ree::Emulator,
}

impl Place {
    pub fn open(path: &Path, options: ree::Options) -> anyhow::Result<Self> {
        let engine = ree::Engine::new(ree::Options {
            mode: "edit".into(),
            ..options
        })
        .map_err(anyhow::Error::msg)?;

        let emulator = ree::Emulator::start(engine, &ree::mount::ProjectSpec::default())
            .map_err(anyhow::Error::msg)?;

        let place = Self { emulator };

        ree::project::load_snapshot(place.engine(), path, place.world().game)
            .map_err(anyhow::Error::msg)?;
        Ok(place)
    }

    pub fn engine(&self) -> &ree::Engine {
        &self.emulator.engine
    }

    pub fn reflection(&self) -> &ree::Reflection {
        &self.engine().reflection
    }

    pub fn world(&self) -> ree::World {
        self.engine().world()
    }

    pub fn state(&self) -> Ref<'_, ree::State> {
        self.engine().state.borrow()
    }

    pub fn state_mut(&self) -> RefMut<'_, ree::State> {
        self.engine().state.borrow_mut()
    }

    pub fn hooks(&self) -> Ref<'_, ree::Hooks> {
        self.engine().hooks.borrow()
    }

    pub fn dom(&self) -> Ref<'_, ree::Dom> {
        Ref::map(self.state(), |state| &state.dom)
    }

    pub fn dom_version(&self) -> DomVersion {
        DomVersion::of(&self.dom())
    }

    pub fn name(&self, id: ree::InstanceId) -> String {
        self.dom()
            .get(id)
            .map(|instance| instance.name.to_str_lossy().to_string())
            .unwrap_or_default()
    }

    pub fn class_id(&self, id: ree::InstanceId) -> ree::ClassId {
        self.dom().class_of(id)
    }

    pub fn class_name(&self, id: ree::InstanceId) -> &str {
        &self.reflection().class(self.class_id(id)).name
    }

    pub fn full_name(&self, id: ree::InstanceId) -> String {
        self.dom().full_name(self.reflection(), id)
    }

    pub fn parent(&self, id: ree::InstanceId) -> Option<ree::InstanceId> {
        self.dom().parent_of(id)
    }

    pub fn children(&self, id: ree::InstanceId) -> Vec<ree::InstanceId> {
        self.dom().children_of(id).to_vec()
    }

    pub fn sorted_children(&self, id: ree::InstanceId) -> Vec<ree::InstanceId> {
        let mut children = self.children(id);
        children.sort_by_cached_key(|&child| (self.class_name(child), self.name(child)));
        children
    }

    pub fn has_children(&self, id: ree::InstanceId) -> bool {
        !self.dom().children_of(id).is_empty()
    }

    pub fn service(&self, class: ree::ClassId) -> Option<ree::InstanceId> {
        self.dom().find_child_of_class(self.world().game, class)
    }

    pub fn insert(
        &self,
        parent: ree::InstanceId,
        class: ree::ClassId,
    ) -> anyhow::Result<ree::InstanceId> {
        let name = &self.reflection().class(class).name;
        ree::instance::new_instance(
            &mut self.state_mut(),
            self.reflection(),
            &self.hooks(),
            name,
            Some(parent),
        )
        .map_err(|error| anyhow::anyhow!("couldn't insert {name}: {error:?}"))
    }

    pub fn get(&self, id: ree::InstanceId, name: ree::NameId) -> Option<ree::Value> {
        let engine = self.engine();
        let lua: &ree::mlua::Lua = &self.emulator.lua;
        let getter = engine
            .behaviors
            .borrow()
            .find_getter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match getter {
            Some(getter) => getter(lua, &self.emulator.engine, id)
                .ok()
                .map(|value| ree::lua::convert::from_lua(&value)),
            None => self.dom().raw_get(id, name).cloned(),
        }
    }

    pub fn set(
        &self,
        id: ree::InstanceId,
        name: ree::NameId,
        value: ree::Value,
    ) -> anyhow::Result<()> {
        let engine = self.engine();
        let lua: &ree::mlua::Lua = &self.emulator.lua;
        let setter = engine
            .behaviors
            .borrow()
            .find_setter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match setter {
            Some(setter) => {
                let value = ree::lua::convert::to_lua(lua, engine, &value)
                    .map_err(|error| anyhow::anyhow!("{error}"))?;
                setter(lua, &self.emulator.engine, id, value)
                    .map_err(|flow| anyhow::anyhow!("{flow:?}"))?;
            }
            None => {
                ree::instance::raw_set(
                    &mut self.state_mut(),
                    self.reflection(),
                    &self.hooks(),
                    id,
                    name,
                    value,
                );
            }
        }

        Ok(())
    }

    pub fn get_as<T: DataType>(&self, id: ree::InstanceId, name: ree::NameId) -> Option<T> {
        T::from_value(&self.get(id, name)?)
    }

    pub fn set_as<T: DataType>(
        &self,
        id: ree::InstanceId,
        name: ree::NameId,
        value: T,
    ) -> anyhow::Result<()> {
        self.set(id, name, value.into_value())
    }

    pub fn rename(&self, id: ree::InstanceId, name: &str) -> anyhow::Result<()> {
        let name_id = self
            .reflection()
            .name_id("Name")
            .ok_or_else(|| anyhow::anyhow!("no Name property"))?;
        self.set(id, name_id, ree::Value::String(name.into()))
    }

    pub fn set_parent(
        &self,
        ids: &[ree::InstanceId],
        parent: Option<ree::InstanceId>,
    ) -> anyhow::Result<()> {
        let mut state = self.state_mut();
        let hooks = self.hooks();
        for &id in ids {
            ree::instance::set_parent(&mut state, self.reflection(), &hooks, id, parent)
                .map_err(|error| anyhow::anyhow!("couldn't set parent of {id:?}: {error:?}"))?;
        }
        Ok(())
    }

    pub fn can_reparent(&self, id: ree::InstanceId) -> bool {
        let dom = self.dom();
        let Some(instance) = dom.get(id) else {
            return false;
        };
        let class = self.reflection().class(instance.class);
        !class.service
            && class.parent_lock != ree::reflection::ParentLock::Class
            && !instance.has(ree::dom::flags::PARENT_LOCKED)
    }

    pub fn can_reparent_to(&self, id: ree::InstanceId, parent: ree::InstanceId) -> bool {
        self.can_reparent(id) && id != parent && !self.is_descendant_of(parent, id)
    }

    pub fn is_descendant_of(&self, id: ree::InstanceId, ancestor: ree::InstanceId) -> bool {
        self.dom().is_descendant_of(id, ancestor)
    }

    pub fn is_a(&self, id: ree::InstanceId, class: &str) -> bool {
        self.reflection().is_a(self.class_id(id), class)
    }

    pub fn exists(&self, id: ree::InstanceId) -> bool {
        self.dom().get(id).is_some()
    }

    pub fn is_in_game(&self, id: ree::InstanceId) -> bool {
        let game = self.world().game;
        let mut current = Some(id);
        while let Some(ancestor) = current {
            if ancestor == game {
                return true;
            }
            current = self.parent(ancestor);
        }
        false
    }
}
