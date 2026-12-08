use crate::{
    action::{ActionId, Actions},
    menu::{Menu, MenuBar, MenuItem},
};
use std::sync::{Arc, mpsc};

#[derive(PartialEq, Eq)]
enum Shape {
    Open(&'static str),
    Close,
    Separator,
    Action(ActionId, bool),
}

enum Native {
    Plain(muda::MenuItem),
    Check(muda::CheckMenuItem),
}

pub struct NativeMenu {
    _root: muda::Menu,
    shape: Vec<Shape>,
    items: Vec<(ActionId, Native)>,
    events: mpsc::Receiver<muda::MenuEvent>,
}

impl NativeMenu {
    pub fn new(ctx: &egui::Context) -> Self {
        let (sender, events) = mpsc::channel();
        let ctx = ctx.clone();

        muda::MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            if sender.send(event).is_ok() {
                ctx.request_repaint();
            }
        })));

        Self {
            _root: muda::Menu::new(),
            shape: Vec::new(),
            items: Vec::new(),
            events,
        }
    }

    pub fn sync(&mut self, bar: &MenuBar, actions: &impl Actions) {
        let shape = Self::shape(bar, actions);

        if shape == self.shape {
            self.refresh(actions);
            return;
        }

        if let Err(error) = self.rebuild(bar, actions) {
            log::error!("native menu: {error:#}");
        }
        self.shape = shape;
    }

    pub fn poll(&self) -> Vec<ActionId> {
        self.events
            .try_iter()
            .filter_map(|event| {
                self.items
                    .iter()
                    .map(|(id, _)| *id)
                    .find(|id| event.id.0 == id.0)
            })
            .collect()
    }

    fn shape(bar: &MenuBar, actions: &impl Actions) -> Vec<Shape> {
        fn walk(menu: &Menu, actions: &impl Actions, shape: &mut Vec<Shape>) {
            shape.push(Shape::Open(menu.title));
            for item in &menu.items {
                match item {
                    MenuItem::Action(id) => {
                        shape.push(Shape::Action(*id, actions.state(*id).checked.is_some()));
                    }
                    MenuItem::Separator => shape.push(Shape::Separator),
                    MenuItem::Submenu(submenu) => walk(submenu, actions, shape),
                }
            }
            shape.push(Shape::Close);
        }

        let mut shape = Vec::new();
        for menu in &bar.0 {
            walk(menu, actions, &mut shape);
        }
        shape
    }

    fn refresh(&self, actions: &impl Actions) {
        for (id, native) in &self.items {
            let state = actions.state(*id);
            match native {
                Native::Plain(item) => item.set_enabled(state.enabled),
                Native::Check(item) => {
                    item.set_enabled(state.enabled);
                    item.set_checked(state.checked.unwrap_or_default());
                }
            }
        }
    }

    fn rebuild(&mut self, bar: &MenuBar, actions: &impl Actions) -> anyhow::Result<()> {
        let root = muda::Menu::new();
        let mut items = Vec::new();

        let app = muda::Submenu::new("Atelier", true);
        app.append(&muda::PredefinedMenuItem::about(None, None))?;
        app.append(&muda::PredefinedMenuItem::separator())?;
        app.append(&muda::PredefinedMenuItem::services(None))?;
        app.append(&muda::PredefinedMenuItem::separator())?;
        app.append(&muda::PredefinedMenuItem::hide(None))?;
        app.append(&muda::PredefinedMenuItem::hide_others(None))?;
        app.append(&muda::PredefinedMenuItem::show_all(None))?;
        app.append(&muda::PredefinedMenuItem::separator())?;
        app.append(&muda::PredefinedMenuItem::quit(None))?;
        root.append(&app)?;

        for menu in &bar.0 {
            root.append(&Self::submenu(menu, actions, &mut items)?)?;
        }

        root.init_for_nsapp();
        self._root = root;
        self.items = items;
        Ok(())
    }

    fn submenu(
        menu: &Menu,
        actions: &impl Actions,
        items: &mut Vec<(ActionId, Native)>,
    ) -> anyhow::Result<muda::Submenu> {
        let submenu = muda::Submenu::new(menu.title, true);

        for item in &menu.items {
            match item {
                MenuItem::Separator => submenu.append(&muda::PredefinedMenuItem::separator())?,

                MenuItem::Submenu(inner) => {
                    submenu.append(&Self::submenu(inner, actions, items)?)?
                }

                MenuItem::Action(id) => {
                    let state = actions.state(*id);
                    let label = actions.label(*id);

                    if let Some(checked) = state.checked {
                        let native =
                            muda::CheckMenuItem::with_id(id.0, label, state.enabled, checked, None);
                        submenu.append(&native)?;
                        items.push((*id, Native::Check(native)));
                    } else {
                        let native = muda::MenuItem::with_id(id.0, label, state.enabled, None);
                        submenu.append(&native)?;
                        items.push((*id, Native::Plain(native)));
                    }
                }
            }
        }

        Ok(submenu)
    }
}
