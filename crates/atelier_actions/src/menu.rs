use atelier_ui::theme::Theme;

use crate::{
    action::{ActionId, Actions},
    keymap::Keymap,
};

pub struct MenuBar(pub Vec<Menu>);

pub struct Menu {
    pub title: &'static str,
    pub items: Vec<MenuItem>,
}

pub enum MenuItem {
    Action(ActionId),
    Separator,
    Submenu(Menu),
}

impl MenuItem {
    fn collect_actions(&self, actions: &mut Vec<ActionId>) {
        match self {
            Self::Action(id) => actions.push(*id),
            Self::Separator => {}
            Self::Submenu(menu) => {
                for item in &menu.items {
                    item.collect_actions(actions);
                }
            }
        }
    }

    pub fn show(
        &self,
        ui: &mut egui::Ui,
        actions: &impl Actions,
        keymap: &Keymap,
    ) -> Option<ActionId> {
        match self {
            Self::Separator => {
                ui.add(egui::Separator::default().spacing(Theme::of(ui).spacing));
                None
            }

            Self::Submenu(menu) => menu.show(ui, actions, keymap),

            Self::Action(id) => {
                let state = actions.state(*id);
                let mut button = egui::Button::new(actions.label(*id));

                if let Some(checked) = state.checked {
                    button = button.selected(checked);
                }

                if let Some(shortcut) = keymap.shortcut(id.0) {
                    button = button.shortcut_text(ui.ctx().format_shortcut(&shortcut));
                }

                ui.add_enabled(state.enabled, button)
                    .clicked()
                    .then_some(*id)
            }
        }
    }
}

impl Menu {
    pub fn show(
        &self,
        ui: &mut egui::Ui,
        actions: &impl Actions,
        keymap: &Keymap,
    ) -> Option<ActionId> {
        ui.menu_button(self.title, |ui| {
            let mut clicked = None;
            for item in &self.items {
                clicked = item.show(ui, actions, keymap).or(clicked);
            }
            clicked
        })
        .inner
        .flatten()
    }
}

impl MenuBar {
    pub fn merge(&mut self, other: Self) {
        for menu in other.0 {
            match self
                .0
                .iter_mut()
                .find(|existing| existing.title == menu.title)
            {
                Some(existing) => {
                    if !existing.items.is_empty() {
                        existing.items.push(MenuItem::Separator);
                    }
                    existing.items.extend(menu.items);
                }
                None => self.0.push(menu),
            }
        }
    }

    pub fn actions(&self) -> Vec<ActionId> {
        let mut actions = Vec::new();
        for menu in &self.0 {
            for item in &menu.items {
                item.collect_actions(&mut actions);
            }
        }
        actions
    }

    pub fn show(
        &self,
        ui: &mut egui::Ui,
        actions: &impl Actions,
        keymap: &Keymap,
    ) -> Option<ActionId> {
        egui::MenuBar::new()
            .ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.spacing_mut().button_padding.x = Theme::of(ui).spacing;
                let mut clicked = None;
                for menu in &self.0 {
                    clicked = menu.show(ui, actions, keymap).or(clicked);
                }
                clicked
            })
            .inner
    }
}
