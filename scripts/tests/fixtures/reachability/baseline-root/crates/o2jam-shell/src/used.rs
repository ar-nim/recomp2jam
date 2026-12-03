//! Production function with a real caller and a reexported API.

pub fn used_by_consumer() -> u32 {
    1
}

pub fn reexported_api() -> u32 {
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seam_guard_calls_both_functions() {
        assert_eq!(used_by_consumer(), 1);
        assert_eq!(reexported_api(), 2);
    }
}
