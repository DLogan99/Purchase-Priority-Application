//! Optional evidence for comparing purchases. These values do not change scores.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnedImpact {
    Helps,
    Neutral,
    Hinders,
}

impl OwnedImpact {
    pub const ALL: [Self; 3] = [Self::Helps, Self::Neutral, Self::Hinders];

    pub fn label(self) -> &'static str {
        match self {
            Self::Helps => "Helps",
            Self::Neutral => "Neutral",
            Self::Hinders => "Hinders",
        }
    }
}

/// Both prices must describe the same unit. A missing or zero reference is unrated.
pub fn savings_percent(reference: Option<u64>, candidate: Option<u64>) -> Option<f64> {
    let (reference, candidate) = (reference?, candidate?);
    if reference == 0 {
        return None;
    }
    Some((i128::from(reference) - i128::from(candidate)) as f64 / reference as f64 * 100.0)
}
