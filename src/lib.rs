pub fn hello() -> &'static str {
    "hello from stress test"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        assert_eq!(hello(), "hello from stress test");
    }
}
