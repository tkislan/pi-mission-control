use super::*;

#[test]
fn allows_several_spaces_before_the_value_but_none_in_it() {
    for (header, expected) in [
        ("Bearer  some-key", Some("some-key")),
        ("Bearer some key", None),
    ] {
        let header = HeaderValue::from_static(header);

        assert_eq!(bearer_value(&header), expected, "{header:?}");
    }
}
