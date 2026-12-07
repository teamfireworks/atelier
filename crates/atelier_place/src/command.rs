use crate::session::Session;

#[derive(Clone, Debug)]
pub enum Command {
    Insert {
        parents: Vec<ree::InstanceId>,
        class: ree::ClassId,
    },

    SetSelection(Vec<ree::InstanceId>),

    SetProperty {
        id: ree::InstanceId,
        name: ree::NameId,
        value: ree::Value,
    },

    Reparent {
        ids: Vec<ree::InstanceId>,
        parent: ree::InstanceId,
    },

    Destroy(Vec<ree::InstanceId>),

    Batch(Vec<Self>),
}

impl Command {
    pub fn changes_place(&self) -> bool {
        match self {
            Self::SetSelection(_) => false,
            Self::Batch(commands) => commands.iter().any(Self::changes_place),
            Self::Insert { .. }
            | Self::SetProperty { .. }
            | Self::Reparent { .. }
            | Self::Destroy(_) => true,
        }
    }

    pub fn apply(self, session: &mut Session) -> anyhow::Result<Self> {
        match self {
            Self::Insert { parents, class } => {
                let mut children = Vec::with_capacity(parents.len());
                for parent in parents {
                    match session.place.insert(parent, class) {
                        Ok(child) => children.push(child),
                        Err(error) => {
                            Self::rollback(session, Self::Destroy(children));
                            return Err(error);
                        }
                    }
                }

                let previous = std::mem::replace(&mut session.selection, children.clone());
                Ok(Self::Batch(vec![
                    Self::Destroy(children),
                    Self::SetSelection(previous),
                ]))
            }

            Self::SetSelection(selection) => Ok(Self::SetSelection(std::mem::replace(
                &mut session.selection,
                selection,
            ))),

            Self::SetProperty { id, name, value } => {
                let previous = session.place.get(id, name);
                session.place.set(id, name, value)?;

                Ok(match previous {
                    Some(value) => Self::SetProperty { id, name, value },
                    None => Self::Batch(Vec::new()),
                })
            }

            Self::Reparent { ids, parent } => {
                let restore = Self::restore_parents(session, &ids);
                if let Err(error) = session.place.set_parent(&ids, Some(parent)) {
                    Self::rollback(session, restore);
                    return Err(error);
                }
                Ok(restore)
            }

            Self::Destroy(ids) => {
                let previous = session.selection.clone();
                let restore = Self::restore_parents(session, &ids);
                let result = session.place.set_parent(&ids, None);

                let place = &session.place;
                session.selection.retain(|&id| place.is_in_game(id));

                if let Err(error) = result {
                    Self::rollback(session, restore);
                    session.selection = previous;
                    return Err(error);
                }

                Ok(Self::Batch(vec![restore, Self::SetSelection(previous)]))
            }

            Self::Batch(commands) => {
                let mut inverses = Vec::with_capacity(commands.len());
                for command in commands {
                    match command.apply(session) {
                        Ok(inverse) => inverses.push(inverse),
                        Err(error) => {
                            inverses.reverse();
                            Self::rollback(session, Self::Batch(inverses));
                            return Err(error);
                        }
                    }
                }
                inverses.reverse();
                Ok(Self::Batch(inverses))
            }
        }
    }

    fn restore_parents(session: &Session, ids: &[ree::InstanceId]) -> Self {
        Self::Batch(
            ids.iter()
                .filter_map(|&id| {
                    session.place.parent(id).map(|parent| Self::Reparent {
                        ids: vec![id],
                        parent,
                    })
                })
                .collect(),
        )
    }

    fn rollback(session: &mut Session, inverse: Self) {
        if let Err(error) = inverse.apply(session) {
            log::error!("couldn't roll back failed command: {error:#}");
        }
    }
}
