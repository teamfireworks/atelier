use crate::commands::Command;
use atelier_place::Place;

pub mod chrome;
pub mod commands;
pub mod history;
pub mod panels;
pub mod view;

pub struct Pick {
    pub ids: Vec<ree::InstanceId>,
    pub name: ree::NameId,
    pub class: Box<str>,
}

pub struct Editor {
    pub place: Place,
    pub commands: Vec<Command>,
    pub selection: Vec<ree::InstanceId>,
    pub picking: Option<Pick>,
}

impl Editor {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            commands: vec![],
            selection: vec![],
            picking: None,
        }
    }

    pub fn pick(&mut self, target: ree::InstanceId) {
        let Some(pick) = self.picking.take() else {
            return;
        };

        if !self.place.is_a(target, &pick.class) {
            self.picking = Some(pick);
            return;
        }

        for id in pick.ids {
            self.commands.push(Command::SetProperty {
                id,
                name: pick.name,
                value: ree::Value::Instance(target),
            });
        }
    }

    pub fn flush_commands(&mut self) {
        for command in std::mem::take(&mut self.commands) {
            let _ = command.run(self);
        }
    }
}
