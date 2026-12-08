#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ActionId(pub &'static str);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub enabled: bool,
    pub checked: Option<bool>,
}

impl State {
    pub const ENABLED: Self = Self {
        enabled: true,
        checked: None,
    };

    pub fn enabled(enabled: bool) -> Self {
        Self {
            enabled,
            checked: None,
        }
    }

    pub fn checked(checked: bool) -> Self {
        Self {
            enabled: true,
            checked: Some(checked),
        }
    }
}

pub trait Actions {
    fn label(&self, id: ActionId) -> &'static str;
    fn state(&self, id: ActionId) -> State;
    fn run(&mut self, id: ActionId) -> anyhow::Result<()>;
}

type Run<C> = Box<dyn Fn(&mut C) -> anyhow::Result<()>>;
type Query<C> = Box<dyn Fn(&C) -> State>;

struct Definition<C> {
    id: ActionId,
    label: &'static str,
    run: Run<C>,
    state: Query<C>,
}

pub struct Registry<C> {
    definitions: Vec<Definition<C>>,
}

impl<C> Default for Registry<C> {
    fn default() -> Self {
        Self {
            definitions: Vec::new(),
        }
    }
}

impl<C> Registry<C> {
    pub fn add(
        &mut self,
        id: ActionId,
        label: &'static str,
        run: impl Fn(&mut C) -> anyhow::Result<()> + 'static,
        state: impl Fn(&C) -> State + 'static,
    ) {
        if self.contains(id) {
            log::warn!("action {} registered twice", id.0);
            return;
        }

        self.definitions.push(Definition {
            id,
            label,
            run: Box::new(run),
            state: Box::new(state),
        });
    }

    fn get(&self, id: ActionId) -> Option<&Definition<C>> {
        self.definitions
            .iter()
            .find(|definition| definition.id == id)
    }

    pub fn contains(&self, id: ActionId) -> bool {
        self.get(id).is_some()
    }

    pub fn find(&self, name: &str) -> Option<ActionId> {
        self.definitions
            .iter()
            .map(|definition| definition.id)
            .find(|id| id.0 == name)
    }

    pub fn label(&self, id: ActionId) -> Option<&'static str> {
        self.get(id).map(|definition| definition.label)
    }

    pub fn state(&self, id: ActionId, context: &C) -> Option<State> {
        self.get(id).map(|definition| (definition.state)(context))
    }

    pub fn run(&self, id: ActionId, context: &mut C) -> Option<anyhow::Result<()>> {
        self.get(id).map(|definition| (definition.run)(context))
    }
}
