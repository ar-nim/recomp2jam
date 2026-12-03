pub fn call() -> u32 {
    o2jam_shell::used_by_consumer()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumer_calls_the_shell_function() {
        assert_eq!(call(), 1);
    }
}
