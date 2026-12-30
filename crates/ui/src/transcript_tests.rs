use serde_json::json;

use super::*;

#[test]
fn groups_the_steps_between_texts_and_finds_the_result_of_each_call() {
    let entries: Vec<TranscriptEntry> = serde_json::from_value(json!([
        {"type": "assistant", "id": "0", "timestamp": "", "content": [
            {"type": "toolCall", "id": "a", "name": "grep", "arguments": null},
        ]},
        {"type": "assistant", "id": "1", "timestamp": "", "content": [
            {"type": "thinking", "text": ""},
            {"type": "thinking", "text": "Hm"},
            {"type": "toolCall", "id": "a", "name": "read", "arguments": null},
            {"type": "toolCall", "id": "b", "name": "ls", "arguments": null},
            {"type": "toolCall", "id": "a", "name": "find", "arguments": null},
        ]},
        {
            "type": "toolResult",
            "id": "2",
            "timestamp": "",
            "toolCallId": "b",
            "text": "B",
            "isError": false,
        },
        {
            "type": "toolResult",
            "id": "3",
            "timestamp": "",
            "toolCallId": "a",
            "text": "A",
            "isError": true,
        },
        {
            "type": "toolResult",
            "id": "4",
            "timestamp": "",
            "toolCallId": "a",
            "text": "C",
            "isError": false,
        },
        {"type": "assistant", "id": "5", "timestamp": "", "content": [
            {"type": "thinking", "text": "Oh"},
            {"type": "text", "text": "Done"},
            {"type": "toolCall", "id": "a", "name": "bash", "arguments": null},
        ]},
    ]))
    .unwrap();
    let call = |name, result| {
        Step::ToolCall(ToolCall {
            name,
            arguments: &Value::Null,
            result,
        })
    };
    let result = |text, is_error| Some(ToolResult { text, is_error });

    assert_eq!(
        blocks(&entries),
        [
            Block::Steps(vec![
                call("grep", None),
                Step::Thought("Hm"),
                call("read", result("A", true)),
                call("ls", result("B", false)),
                call("find", result("C", false)),
                Step::Thought("Oh"),
            ]),
            Block::Text("Done"),
            Block::Steps(vec![call("bash", None)]),
        ]
    );
}

#[test]
fn reads_edits_in_every_shape_that_pi_accepts() {
    let edit = |old: &str, new: &str| Edit {
        old: old.to_owned(),
        new: new.to_owned(),
    };
    let sent = json!({"oldText": "a", "newText": "b"});

    for accepted in [
        json!({"edits": [sent]}),
        json!({"edits": sent}),
        json!({"edits": r#"[{"oldText": "a", "newText": "b"}]"#}),
        json!({"edits": r#"{"oldText": "a", "newText": "b"}"#}),
        sent.clone(),
    ] {
        assert_eq!(edits(&accepted), Some(vec![edit("a", "b")]), "{accepted}");
    }

    let both = json!({"edits": [sent], "oldText": "c", "newText": "d"});
    assert_eq!(edits(&both), Some(vec![edit("a", "b"), edit("c", "d")]));

    for refused in [
        json!({}),
        json!({"edits": []}),
        json!({"edits": "[{"}),
        json!({"edits": [sent, {"newText": "b"}]}),
    ] {
        assert_eq!(edits(&refused), None, "{refused}");
    }
}
