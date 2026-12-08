use crate::{Editor, layout::Pane};
use atelier_actions::{
    action::{ActionId, Registry, State},
    menu::{Menu, MenuBar, MenuItem},
};
use atelier_place::command::Command;

pub const DELETE: ActionId = ActionId("edit.delete");
pub const SELECT_ALL: ActionId = ActionId("edit.select_all");
pub const DESELECT: ActionId = ActionId("edit.deselect");
pub const SHOW_EXPLORER: ActionId = ActionId("window.explorer");
pub const SHOW_PROPERTIES: ActionId = ActionId("window.properties");
pub const SHOW_OUTPUT: ActionId = ActionId("window.output");
pub const SHOW_VIEWPORT: ActionId = ActionId("window.viewport");

impl Editor {
    pub fn actions() -> Registry<Self> {
        let mut registry = Registry::<Self>::default();

        registry.add(
            DELETE,
            "Delete",
            |editor| {
                let ids = editor.session.selection.clone();
                editor.session.push(Command::Destroy(ids));
                Ok(())
            },
            |editor| State::enabled(!editor.session.selection.is_empty()),
        );

        registry.add(
            SELECT_ALL,
            "Select All",
            |editor| {
                let workspace = editor.session.place.world().workspace;
                let ids = editor.session.place.children(workspace);
                editor.session.push(Command::SetSelection(ids));
                Ok(())
            },
            |_| State::ENABLED,
        );

        registry.add(
            DESELECT,
            "Deselect",
            |editor| {
                editor.session.push(Command::SetSelection(Vec::new()));
                Ok(())
            },
            |editor| State::enabled(!editor.session.selection.is_empty()),
        );

        Self::add_pane(&mut registry, SHOW_EXPLORER, "Explorer", Pane::Explorer);
        Self::add_pane(
            &mut registry,
            SHOW_PROPERTIES,
            "Properties",
            Pane::Properties,
        );
        Self::add_pane(&mut registry, SHOW_OUTPUT, "Output", Pane::Output);
        Self::add_pane(&mut registry, SHOW_VIEWPORT, "Viewport", Pane::Viewport);

        registry
    }

    pub fn menu() -> MenuBar {
        MenuBar(vec![
            Menu {
                title: "Edit",
                items: vec![
                    MenuItem::Action(DELETE),
                    MenuItem::Separator,
                    MenuItem::Action(SELECT_ALL),
                    MenuItem::Action(DESELECT),
                ],
            },
            Menu {
                title: "Window",
                items: vec![
                    MenuItem::Action(SHOW_EXPLORER),
                    MenuItem::Action(SHOW_PROPERTIES),
                    MenuItem::Action(SHOW_OUTPUT),
                    MenuItem::Action(SHOW_VIEWPORT),
                ],
            },
        ])
    }

    fn add_pane(registry: &mut Registry<Self>, id: ActionId, label: &'static str, pane: Pane) {
        registry.add(
            id,
            label,
            move |editor| {
                if let Some(tile) = editor.layout.tree.tiles.find_pane(&pane) {
                    let visible = editor.layout.tree.tiles.is_visible(tile);
                    editor.layout.tree.tiles.set_visible(tile, !visible);
                }
                Ok(())
            },
            move |editor| {
                let tiles = &editor.layout.tree.tiles;
                State::checked(
                    tiles
                        .find_pane(&pane)
                        .is_some_and(|tile| tiles.is_visible(tile)),
                )
            },
        );
    }
}
