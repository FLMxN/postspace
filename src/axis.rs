#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Axis {
    Market,
    Autonomy,
    Progress,
    Cosmism,
    Exopolitics,
}

impl Axis {
    pub const ALL: [Self; 5] = [
        Self::Market,
        Self::Autonomy,
        Self::Progress,
        Self::Cosmism,
        Self::Exopolitics,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Market => 0,
            Self::Autonomy => 1,
            Self::Progress => 2,
            Self::Cosmism => 3,
            Self::Exopolitics => 4,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Market => "Market",
            Self::Autonomy => "Autonomy",
            Self::Progress => "Progress",
            Self::Cosmism => "Cosmism",
            Self::Exopolitics => "Exopolitics",
        }
    }

    pub const fn positive_pole(self) -> &'static str {
        match self {
            Self::Market => "market",
            Self::Autonomy => "autonomy",
            Self::Progress => "progress and enhancement",
            Self::Cosmism => "maximalism",
            Self::Exopolitics => "particularism",
        }
    }

    pub const fn negative_pole(self) -> &'static str {
        match self {
            Self::Market => "planning",
            Self::Autonomy => "regime",
            Self::Progress => "tradition and nature",
            Self::Cosmism => "minimalism",
            Self::Exopolitics => "universalism",
        }
    }
}
