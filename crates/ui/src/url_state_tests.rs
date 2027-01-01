use super::*;

#[test]
fn a_query_keeps_a_closed_list_and_loses_what_is_not_about_a_panel() {
    let panels = Panels::from("left=closed&right=ajar&other=open");

    let expected = Panels {
        left: Some(false),
        right: None,
        file: None,
    };
    assert_eq!(panels, expected);
    assert_eq!(panels.to_string(), "left=closed");
}

#[test]
fn a_link_has_no_question_mark_when_nothing_follows_it() {
    assert_eq!(UrlState::default().to_string(), "/");
}

#[test]
fn a_file_name_can_have_characters_with_a_meaning_in_urls() {
    let panels = Panels {
        left: None,
        right: Some(RightPanelState::Open(Tab::Files)),
        file: Some("notes/100% #1 & it's.md".to_owned()),
    };

    assert_eq!(
        panels.to_string(),
        "right=files&file=notes/100%25%20%231%20%26%20it%27s.md"
    );
    // The router decodes the query first.
    let decoded = "right=files&file=notes/100% #1 & it's.md";
    assert_eq!(Panels::from(decoded), panels);
}

#[test]
fn a_link_to_a_session_keeps_the_open_file_only_on_the_same_host() {
    let url_state = UrlState {
        session: Some(OpenSession {
            host: "build-box".to_owned(),
            id: "a".to_owned(),
        }),
        panels: Panels {
            left: None,
            right: Some(RightPanelState::Open(Tab::Files)),
            file: Some("src/main.ts".to_owned()),
        },
    };

    assert_eq!(
        url_state.session_url("build-box", "b"),
        "/hosts/build-box/sessions/b?right=files&file=src/main.ts"
    );
    assert_eq!(
        url_state.session_url("laptop", "c"),
        "/hosts/laptop/sessions/c?right=files"
    );
}
