//! Sheet arm with only a seam caller, plus items the audit must exclude.

pub struct Page {
    current: u32,
}

impl Page {
    #[must_use]
    pub const fn current(&self) -> u32 {
        self.current
    }
}

trait Handler {
    fn handle(&self);
}

impl Handler for Page {
    fn handle(&self) {}
}

pub fn orphaned_sheet_arm() -> u32 {
    1
}

pub fn brand_new_orphan() -> u32 {
    3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seam_guard_calls_the_arm() {
        assert_eq!(orphaned_sheet_arm(), 1);
        assert_eq!(Page { current: 2 }.current(), 2);
        Page { current: 2 }.handle();
    }
}
