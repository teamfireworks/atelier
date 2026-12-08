pub struct MenuBar<A>(pub Vec<Menu<A>>);

pub struct Menu<A> {
    pub title: &'static str,
    pub items: Vec<MenuItem<A>>,
}

pub enum MenuItem<A> {
    Action(A),
    Separator,
    Submenu(Menu<A>),
}

impl<A> MenuItem<A> {
    pub fn map<B>(self, map: &impl Fn(A) -> B) -> MenuItem<B> {
        match self {
            Self::Action(action) => MenuItem::Action(map(action)),
            Self::Separator => MenuItem::Separator,
            Self::Submenu(menu) => MenuItem::Submenu(menu.map(map)),
        }
    }

    pub fn collect_actions(&self, actions: &mut Vec<A>)
    where
        A: Copy,
    {
        match self {
            Self::Action(action) => actions.push(*action),
            Self::Separator => {}
            Self::Submenu(menu) => {
                for item in &menu.items {
                    item.collect_actions(actions);
                }
            }
        }
    }
}

impl<A> Menu<A> {
    pub fn map<B>(self, map: &impl Fn(A) -> B) -> Menu<B> {
        Menu {
            title: self.title,
            items: self.items.into_iter().map(|item| item.map(map)).collect(),
        }
    }
}

impl<A> MenuBar<A> {
    pub fn map<B>(self, map: &impl Fn(A) -> B) -> MenuBar<B> {
        MenuBar(self.0.into_iter().map(|menu| menu.map(map)).collect())
    }

    pub fn merge(&mut self, other: Self) {
        for menu in other.0 {
            match self
                .0
                .iter_mut()
                .find(|existing| existing.title == menu.title)
            {
                Some(existing) => {
                    existing.items.push(MenuItem::Separator);
                    existing.items.extend(menu.items);
                }
                None => self.0.push(menu),
            }
        }
    }

    pub fn collect_actions(&self) -> Vec<A>
    where
        A: Copy,
    {
        let mut actions = Vec::new();
        for menu in &self.0 {
            for item in &menu.items {
                item.collect_actions(&mut actions);
            }
        }
        actions
    }
}
