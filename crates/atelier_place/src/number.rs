pub trait Number: Copy {
    fn format(self) -> String;
    fn parse(text: &str) -> Option<Self>;
}

impl Number for f64 {
    fn format(self) -> String {
        let n = if self == 0.0 { 0.0 } else { self };
        let narrow = n.to_f32();

        if f64::from(narrow) == n {
            narrow.to_string()
        } else {
            n.to_string()
        }
    }

    fn parse(text: &str) -> Option<Self> {
        text.trim().parse().ok()
    }
}

impl Number for f32 {
    fn format(self) -> String {
        f64::from(self).format()
    }

    fn parse(text: &str) -> Option<Self> {
        f64::parse(text).map(Narrow::to_f32)
    }
}

pub trait Narrow {
    fn to_f32(self) -> f32;
    fn to_i32(self) -> i32;
}

impl Narrow for f64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Roblox stores these as f32"
    )]
    fn to_f32(self) -> f32 {
        self as f32
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "Roblox stores these as i32"
    )]
    fn to_i32(self) -> i32 {
        self.round() as i32
    }
}

pub struct Numbers(Vec<f64>);

impl Numbers {
    pub fn parse(text: &str) -> Option<Self> {
        text.split(',')
            .map(|part| f64::parse(part.trim().trim_matches(['{', '}'])))
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }
}
