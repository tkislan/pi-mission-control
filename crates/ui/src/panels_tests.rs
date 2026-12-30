use super::*;

#[test]
fn a_query_keeps_a_closed_list_and_loses_what_is_not_about_a_panel() {
    let panels = Panels::from("left=closed&right=ajar&other=open");

    let expected = Panels {
        left: Some(false),
        right: None,
    };
    assert_eq!(panels, expected);
    assert_eq!(panels.to_string(), "left=closed");
}
