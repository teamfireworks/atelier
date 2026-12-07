use crate::Session;

#[derive(Clone, Debug)]
pub enum Command {
    Insert {
        parent: ree::InstanceId,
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
}

impl Command {
    pub fn run(self, session: &mut Session) -> anyhow::Result<()> {
        match self {
            Self::Insert { parent, class } => {
                let child = session.place.insert(parent, class)?;
                session.selection = vec![child];
            }

            Self::SetSelection(selection) => session.selection = selection,

            Self::SetProperty { id, name, value } => {
                session.place.set(id, name, value)?;
            }

            Self::Reparent { ids, parent } => session.place.reparent(&ids, parent)?,

            Self::Destroy(ids) => {
                session.place.delete(&ids)?;
                session.selection.retain(|id| session.place.is_in_game(*id));
            }
        };

        Ok(())
    }
}
