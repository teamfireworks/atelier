use crate::{Place, command::Command, history::History};

pub struct Session {
    pub(crate) place: Place,
    pub(crate) selection: Vec<ree::InstanceId>,
    pending: Vec<Command>,
    history: History,
}

impl Session {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            selection: Vec::new(),
            pending: Vec::new(),
            history: History::default(),
        }
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn selection(&self) -> &[ree::InstanceId] {
        &self.selection
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn push(&mut self, command: Command) {
        self.pending.push(command);
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn flush(&mut self) {
        for command in std::mem::take(&mut self.pending) {
            let recorded = command.changes_place();
            match command.apply(self) {
                Ok(inverse) if recorded => self.history.record(inverse),
                Ok(_) => {}
                Err(error) => log::error!("command failed: {error:#}"),
            }
        }
    }

    pub fn undo(&mut self) -> anyhow::Result<()> {
        let Some(command) = self.history.take_undo() else {
            return Ok(());
        };
        let inverse = command.apply(self)?;
        self.history.push_redo(inverse);
        Ok(())
    }

    pub fn redo(&mut self) -> anyhow::Result<()> {
        let Some(command) = self.history.take_redo() else {
            return Ok(());
        };
        let inverse = command.apply(self)?;
        self.history.push_undo(inverse);
        Ok(())
    }
}
