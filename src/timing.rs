use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

/// Gregorian calendar date, represented as days since 0001-01-01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(u32);

impl Date {
    pub fn days_until(self, later: Self) -> u32 {
        later.0.saturating_sub(self.0)
    }

    /// Current UTC calendar date. Pass an explicit date to ranking for reproducibility.
    pub fn today_utc() -> Result<Self, String> {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "system date precedes the Unix epoch")?;
        let ordinal = 719_162_u64
            .checked_add(elapsed.as_secs() / 86_400)
            .ok_or("system date is out of range")?;
        if ordinal > Self::ordinal(9999, 12, 31)? as u64 {
            return Err("system date is out of range".into());
        }
        Ok(Self(ordinal as u32))
    }

    fn ordinal(year: u32, month: u32, day: u32) -> Result<u32, String> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return Err("invalid calendar date".into());
        }
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let lengths = [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ];
        if day == 0 || day > lengths[(month - 1) as usize] {
            return Err("invalid calendar date".into());
        }
        let prior = year - 1;
        let prior_months: u32 = lengths[..(month - 1) as usize].iter().sum();
        Ok(365 * prior + prior / 4 - prior / 100 + prior / 400 + prior_months + day - 1)
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Find the year and month containing this ordinal.
        let mut low = 1;
        let mut high = 10000;
        while low + 1 < high {
            let mid = (low + high) / 2;
            if Self::ordinal(mid, 1, 1).expect("valid year") <= self.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        let mut month = 1;
        while month < 12 && Self::ordinal(low, month + 1, 1).expect("valid month") <= self.0 {
            month += 1;
        }
        let day = self.0 - Self::ordinal(low, month, 1).expect("valid month") + 1;
        write!(f, "{low:04}-{month:02}-{day:02}")
    }
}

impl FromStr for Date {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let bytes = input.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
        {
            return Err("date must use YYYY-MM-DD".into());
        }
        let year = input[..4].parse().map_err(|_| "invalid year")?;
        let month = input[5..7].parse().map_err(|_| "invalid month")?;
        let day = input[8..].parse().map_err(|_| "invalid day")?;
        Self::ordinal(year, month, day).map(Self)
    }
}

/// Nonnegative USD cents, recorded for future affordability calculations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price(u64);

impl Price {
    pub fn cents(self) -> u64 {
        self.0
    }
}

impl FromStr for Price {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (whole, fraction) = match input.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (input, None),
        };
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
            return Err("price must be a nonnegative USD amount".into());
        }
        let cents = match fraction {
            None => 0,
            Some(value)
                if (1..=2).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit()) =>
            {
                let n: u64 = value.parse().map_err(|_| "invalid cents")?;
                if value.len() == 1 {
                    n * 10
                } else {
                    n
                }
            }
            Some(_) => return Err("price accepts at most two decimal places".into()),
        };
        let dollars: u64 = whole.parse().map_err(|_| "price is too large")?;
        let total = dollars
            .checked_mul(100)
            .and_then(|v| v.checked_add(cents))
            .ok_or("price is too large")?;
        Ok(Self(total))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PurchaseTiming {
    pub added: Date,
    pub price: Option<Price>,
    /// Days from entry until needed, or no deadline.
    pub needed_in: Option<u32>,
    /// Days required to obtain the item. Zero means immediate availability.
    pub lead_days: u32,
}

impl PurchaseTiming {
    pub fn age_days(self, as_of: Date) -> u32 {
        self.added.days_until(as_of)
    }

    /// Remaining days until the item is needed, clamped at zero.
    pub fn days_until_needed(self, as_of: Date) -> Option<u32> {
        self.needed_in
            .map(|days| days.saturating_sub(self.age_days(as_of)))
    }

    /// Remaining days until action is needed, allowing for lead time.
    pub fn days_until_action(self, as_of: Date) -> Option<u32> {
        self.days_until_needed(as_of)
            .map(|days| days.saturating_sub(self.lead_days))
    }

    pub fn urgency(self, as_of: Date) -> u8 {
        match self.days_until_action(as_of) {
            Some(0) => 5,
            Some(1..=2) => 4,
            Some(3..=7) => 3,
            Some(8..=30) => 2,
            Some(31..=90) => 1,
            _ => 0,
        }
    }
}
