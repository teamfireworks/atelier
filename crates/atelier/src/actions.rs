use crate::{App, Screen};
use atelier_actions::{
    action::{ActionId, Actions, Registry, State},
    menu::{Menu, MenuBar, MenuItem},
};
use atelier_editor::Editor;
use std::rc::Rc;

pub const OPEN: ActionId = ActionId("app.open");
pub const CLOSE: ActionId = ActionId("app.close");

impl App {
    pub fn actions() -> Registry<Self> {
        let mut registry: Registry<App> = Registry::default();

        registry.add(
            OPEN,
            "Open...",
            |app| {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Roblox place", &["rbxl", "rbxlx"])
                    .pick_file()
                {
                    app.open(&path);
                }
                Ok(())
            },
            |_| State::ENABLED,
        );

        registry.add(
            CLOSE,
            "Close Place",
            |app| {
                app.screen = Screen::default();
                Ok(())
            },
            |app| State::enabled(matches!(app.screen, Screen::Editor(_))),
        );

        registry
    }

    pub fn menu(&self) -> MenuBar {
        let mut bar = MenuBar(vec![Menu {
            title: "File",
            items: vec![
                MenuItem::Action(OPEN),
                MenuItem::Separator,
                MenuItem::Action(CLOSE),
            ],
        }]);

        if matches!(self.screen, Screen::Editor(_)) {
            bar.merge(Editor::menu());
        }

        bar
    }

    pub fn find_action(&self, name: &str) -> Option<ActionId> {
        self.actions.find(name).or_else(|| match &self.screen {
            Screen::Editor(editor) => editor.actions.find(name),
            _ => None,
        })
    }

    pub fn dispatch(&mut self, id: ActionId) {
        if let Err(error) = self.run(id) {
            log::error!("{}: {error:#}", id.0);
        }
    }
}

impl Actions for App {
    fn label(&self, id: ActionId) -> &'static str {
        self.actions
            .label(id)
            .or_else(|| match &self.screen {
                Screen::Editor(view) => view.actions.label(id),
                _ => None,
            })
            .unwrap_or(id.0)
    }

    fn state(&self, id: ActionId) -> State {
        self.actions
            .state(id, self)
            .or_else(|| match &self.screen {
                Screen::Editor(view) => view.actions.state(id, view),
                _ => None,
            })
            .unwrap_or(State::enabled(false))
    }

    fn run(&mut self, id: ActionId) -> anyhow::Result<()> {
        let actions = Rc::clone(&self.actions);
        if let Some(result) = actions.run(id, self) {
            return result;
        }

        if let Screen::Editor(view) = &mut self.screen {
            let actions = Rc::clone(&view.actions);
            if let Some(result) = actions.run(id, view) {
                return result;
            }
        }

        Ok(())
    }
}
