#![forbid(unsafe_code)]

#[test]
fn formats_integer_with_preloaded_dependency() {
    let mut buffer = itoa::Buffer::new();
    assert_eq!(buffer.format(42), "42");
}
