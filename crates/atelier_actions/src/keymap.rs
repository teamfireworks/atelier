use std::collections::BTreeMap;

pub struct Keymap {
    bindings: Vec<(egui::KeyboardShortcut, String)>,
}

impl Keymap {
    pub fn parse(json: &str) -> anyhow::Result<Self> {
        let entries: BTreeMap<String, Vec<String>> = serde_json::from_str(json)?;
        let mut bindings = Vec::new();

        for (action, shortcuts) in entries {
            for text in shortcuts {
                match parse_shortcut(&text) {
                    Some(shortcut) => bindings.push((shortcut, action.clone())),
                    None => log::warn!("keymap: can't read shortcut {text:?} for {action}"),
                }
            }
        }

        Ok(Self { bindings })
    }

    pub fn extend(&mut self, other: Self) {
        let overridden: Vec<String> = other
            .bindings
            .iter()
            .map(|(_, action)| action.clone())
            .collect();
        self.bindings
            .retain(|(_, action)| !overridden.contains(action));
        self.bindings.extend(other.bindings);
    }

    pub fn shortcut(&self, action: &str) -> Option<egui::KeyboardShortcut> {
        self.bindings
            .iter()
            .find(|(_, bound)| bound == action)
            .map(|(shortcut, _)| *shortcut)
    }

    pub fn pressed(&self, ctx: &egui::Context) -> Option<&str> {
        if ctx.wants_keyboard_input() {
            return None;
        }

        self.bindings
            .iter()
            .find(|(shortcut, _)| ctx.input_mut(|input| input.consume_shortcut(shortcut)))
            .map(|(_, action)| action.as_str())
    }
}

fn parse_shortcut(text: &str) -> Option<egui::KeyboardShortcut> {
    let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let key = egui::Key::from_name(parts.pop()?)?;
    let mut modifiers = egui::Modifiers::NONE;

    for part in parts {
        modifiers = modifiers
            | match part.to_lowercase().as_str() {
                "cmd" | "command" | "cmdorctrl" => egui::Modifiers::COMMAND,
                "ctrl" | "control" => egui::Modifiers::CTRL,
                "shift" => egui::Modifiers::SHIFT,
                "alt" | "option" => egui::Modifiers::ALT,
                _ => return None,
            };
    }

    Some(egui::KeyboardShortcut::new(modifiers, key))
}
