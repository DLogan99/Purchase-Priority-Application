use std::fmt;
use std::str::FromStr;

/// Nonnegative USD amounts in cents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(i64);

impl Money {
    pub fn from_cents(cents: i64) -> Result<Self, String> {
        if cents < 0 {
            return Err("amount must be nonnegative".into());
        }
        Ok(Self(cents))
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0
            .checked_sub(other.0)
            .filter(|&value| value >= 0)
            .map(Self)
    }
}

impl FromStr for Money {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (dollars, fraction) = match input.split_once('.') {
            Some((dollars, fraction)) => (dollars, Some(fraction)),
            None => (input, None),
        };
        if dollars.is_empty() || !dollars.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err("use a nonnegative decimal dollar amount".into());
        }
        let cents = match fraction {
            None => 0,
            Some(value)
                if (1..=2).contains(&value.len())
                    && value.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                let parsed: i64 = value.parse().map_err(|_| "invalid cents")?;
                if value.len() == 1 {
                    parsed * 10
                } else {
                    parsed
                }
            }
            Some(_) => return Err("use at most two decimal places".into()),
        };
        let dollars: i64 = dollars.parse().map_err(|_| "amount is too large")?;
        let total = dollars
            .checked_mul(100)
            .and_then(|value| value.checked_add(cents))
            .ok_or("amount is too large")?;
        Self::from_cents(total)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "${}.{:02}", self.0 / 100, self.0 % 100)
    }
}
