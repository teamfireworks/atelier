#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct DomVersion {
    pub structure: u64,
    pub write: u64,
    pub name: u32,
}

impl DomVersion {
    pub fn of(dom: &ree::Dom) -> Self {
        Self {
            structure: dom.structure_version,
            write: dom.write_version,
            name: dom.name_version,
        }
    }
}
