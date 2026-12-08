pub trait Actions {
    type Action: Copy + Eq;

    fn run(&mut self, action: &Self::Action) -> anyhow::Result<()>;
    fn meta(&self, action: &Self::Action) -> Meta;
    fn state(&mut self, action: &Self::Action) -> State;
}

pub struct Meta {
    pub label: &'static str,
    pub shortcut: Option<egui::KeyboardShortcut>,
}

pub struct State {
    pub enabled: bool,
    pub checked: Option<bool>,
}
