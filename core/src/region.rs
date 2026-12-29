//! The Windows regional settings Money Grove follows: the currency symbol, separators and date order. The
//! app fills these in from Windows when it starts; tests and new installs use the United States.

use std::sync::RwLock;

#[derive(Debug, Clone)]
pub struct Region {
    pub currency: String,
    pub decimal: String,
    pub group: String,
    /// The short date, as Windows writes it: "M/d/yyyy".
    pub short_date: String,
    pub is_us: bool,
}

impl Default for Region {
    fn default() -> Self {
        Region { currency: "$".into(), decimal: ".".into(), group: ",".into(), short_date: "M/d/yyyy".into(), is_us: true }
    }
}

static REGION: RwLock<Option<Region>> = RwLock::new(None);

pub fn get() -> Region {
    REGION.read().ok().and_then(|r| r.clone()).unwrap_or_default()
}

pub fn set(r: Region) {
    if let Ok(mut w) = REGION.write() {
        *w = Some(r);
    }
}

pub fn is_us() -> bool {
    get().is_us
}
