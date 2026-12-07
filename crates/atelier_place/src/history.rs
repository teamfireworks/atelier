use crate::command::Command;

#[derive(Default)]
pub struct History {
    undo: Vec<Command>,
    redo: Vec<Command>,
}

impl History {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub(crate) fn record(&mut self, inverse: Command) {
        self.undo.push(inverse);
        self.redo.clear();
    }

    pub(crate) fn take_undo(&mut self) -> Option<Command> {
        self.undo.pop()
    }

    pub(crate) fn take_redo(&mut self) -> Option<Command> {
        self.redo.pop()
    }

    pub(crate) fn push_undo(&mut self, inverse: Command) {
        self.undo.push(inverse);
    }

    pub(crate) fn push_redo(&mut self, inverse: Command) {
        self.redo.push(inverse);
    }
}
