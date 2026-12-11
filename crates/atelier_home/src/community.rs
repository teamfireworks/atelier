use std::fmt::Display;

#[derive(Debug, Clone, Copy)]
pub enum Link {
    Discord,
    GitHub,
    YouTube,
}

impl Link {
    pub const ALL: [Link; 3] = [Link::Discord, Link::GitHub, Link::YouTube];

    pub fn url(self) -> &'static str {
        match self {
            Link::Discord => "https://discord.gg/CSZX3uTD2",
            Link::GitHub => "https://github.com/teamfireworks/atelier",
            Link::YouTube => "https://www.youtube.com/@miracIefire",
        }
    }
}
