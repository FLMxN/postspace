#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Axis {
    Market,
    Autonomy,
    Progress,
    Obscurity,
    Revolutionism,
}

impl Axis {
    pub const ALL: [Self; 5] = [
        Self::Market,
        Self::Autonomy,
        Self::Progress,
        Self::Obscurity,
        Self::Revolutionism,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Market => 0,
            Self::Autonomy => 1,
            Self::Progress => 2,
            Self::Obscurity => 3,
            Self::Revolutionism => 4,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Market => "Market",
            Self::Autonomy => "Autonomy",
            Self::Progress => "Progress",
            Self::Obscurity => "Obscurantism",
            Self::Revolutionism => "Revolutionism",
        }
    }

    pub const fn positive_pole(self) -> &'static str {
        match self {
            Self::Market => "free-market",
            Self::Autonomy => "autonomy",
            Self::Progress => "progress and enhancement",
            Self::Obscurity => "obscurantist",
            Self::Revolutionism => "revolution",
        }
    }

    pub const fn negative_pole(self) -> &'static str {
        match self {
            Self::Market => "state-directed",
            Self::Autonomy => "authority",
            Self::Progress => "tradition and nature",
            Self::Obscurity => "plain-speaking",
            Self::Revolutionism => "reformism",
        }
    }
}
