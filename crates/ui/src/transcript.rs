use std::slice;

use dioxus::prelude::*;
use protocol::{AssistantContent, TranscriptEntry};
use serde_json::Value;

use crate::markdown::Markdown;

#[derive(Debug, PartialEq)]
enum Block<'a> {
    Prompt(&'a str),
    Text(&'a str),
    Steps(Vec<Step<'a>>),
    Error(&'a str),
}

#[derive(Debug, PartialEq)]
enum Step<'a> {
    Thought(&'a str),
    ToolCall(ToolCall<'a>),
}

#[derive(Debug, PartialEq)]
struct ToolCall<'a> {
    name: &'a str,
    arguments: &'a Value,
    result: Option<ToolResult<'a>>,
}

impl ToolCall<'_> {
    fn has_failed(&self) -> bool {
        self.result.is_some_and(|result| result.is_error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ToolResult<'a> {
    text: &'a str,
    is_error: bool,
}

fn blocks(entries: &[TranscriptEntry]) -> Vec<Block<'_>> {
    let mut blocks = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        match entry {
            TranscriptEntry::User { text, .. } => blocks.push(Block::Prompt(text)),
            TranscriptEntry::Assistant { content, error, .. } => {
                let mut results = results_of_turn(&entries[index + 1..]);
                for part in content {
                    push_content(&mut blocks, part, &mut results);
                }
                blocks.extend(error.as_deref().map(Block::Error));
            }
            TranscriptEntry::ToolResult { .. } => {}
        }
    }
    blocks
}

fn results_of_turn(entries: &[TranscriptEntry]) -> Vec<(&str, ToolResult<'_>)> {
    let turn = entries
        .iter()
        .take_while(|entry| !matches!(entry, TranscriptEntry::Assistant { .. }));
    let results = turn.filter_map(|entry| match entry {
        TranscriptEntry::ToolResult {
            tool_call_id,
            text,
            is_error,
            ..
        } => {
            let is_error = *is_error;
            Some((tool_call_id.as_str(), ToolResult { text, is_error }))
        }
        _ => None,
    });
    results.collect()
}

fn push_content<'a>(
    blocks: &mut Vec<Block<'a>>,
    content: &'a AssistantContent,
    results: &mut Vec<(&str, ToolResult<'a>)>,
) {
    let step = match content {
        AssistantContent::Text { text } | AssistantContent::Thinking { text }
            if text.trim().is_empty() =>
        {
            return;
        }
        AssistantContent::Text { text } => return blocks.push(Block::Text(text)),
        AssistantContent::Thinking { text } => Step::Thought(text),
        AssistantContent::ToolCall {
            id,
            name,
            arguments,
        } => {
            // IDs can be empty or repeated, but Pi stores the results in the order of the calls.
            let position = results.iter().position(|(call_id, _)| call_id == id);
            let result = position.map(|position| results.remove(position).1);
            Step::ToolCall(ToolCall {
                name,
                arguments,
                result,
            })
        }
    };
    if let Some(Block::Steps(steps)) = blocks.last_mut() {
        steps.push(step);
    } else {
        blocks.push(Block::Steps(vec![step]));
    }
}

pub fn transcript_view(entries: &[TranscriptEntry]) -> Element {
    let blocks = blocks(entries);
    let exchanges = blocks.chunk_by(|_, next| !matches!(next, Block::Prompt(_)));

    rsx! {
        for exchange in exchanges {
            section { class: "flex flex-col gap-4",
                for block in exchange {
                    {block_view(block)}
                }
            }
        }
    }
}

fn block_view(block: &Block<'_>) -> Element {
    match block {
        Block::Prompt(text) => rsx! {
            div {
                "data-testid": "session-prompt",
                class: "sticky top-16 z-1 -my-2 flex flex-col bg-base-100 py-2",
                div { class: "max-h-[min(8rem,25vh)] max-w-[85%] self-end overflow-y-auto rounded-box bg-base-200 px-4 py-2 wrap-anywhere whitespace-pre-wrap",
                    "{text}"
                }
            }
        },
        Block::Text(text) => rsx! {
            Markdown { text: *text }
        },
        Block::Steps(steps) => steps_view(steps),
        Block::Error(text) => rsx! {
            div { "data-testid": "session-error", class: "alert alert-error wrap-anywhere", role: "alert", "{text}" }
        },
    }
}

fn steps_view(steps: &[Step<'_>]) -> Element {
    let calls: Vec<_> = steps
        .iter()
        .filter_map(|step| match step {
            Step::ToolCall(call) => Some(call),
            Step::Thought(_) => None,
        })
        .collect();
    let failed_count = calls.iter().filter(|call| call.has_failed()).count();
    let label = steps_label(calls.len() < steps.len(), calls.len());

    rsx! {
        Fold {
            test_id: "session-steps",
            class: "rounded-box border border-base-300",
            line: rsx! {
                span { class: "opacity-70", "{label}" }
            },
            failure: (failed_count > 0).then(|| format!("{failed_count} failed")),
            for step in steps {
                {step_view(step)}
            }
        }
    }
}

fn steps_label(has_thoughts: bool, call_count: usize) -> String {
    let calls = match call_count {
        1 => "1 tool call".to_owned(),
        _ => format!("{call_count} tool calls"),
    };
    match (has_thoughts, call_count) {
        (true, 0) => "Thinking".to_owned(),
        (true, _) => format!("Thinking, {calls}"),
        (false, _) => calls,
    }
}

fn step_view(step: &Step<'_>) -> Element {
    let (name, argument, failure, details) = match step {
        Step::Thought(text) => (
            "Thinking",
            None,
            None,
            rsx! {
                p { class: "text-sm wrap-anywhere whitespace-pre-wrap opacity-70", "{text}" }
            },
        ),
        Step::ToolCall(call) => (
            call.name,
            ["command", "path", "pattern"]
                .iter()
                .find_map(|key| call.arguments[key].as_str()),
            call.has_failed().then(|| "failed".to_owned()),
            rsx! {
                {arguments_view(call.name, call.arguments)}
                if let Some(result) = call.result {
                    {code_box("bg-base-200", result.text)}
                } else {
                    p { class: "text-sm opacity-70", "No result yet" }
                }
            },
        ),
    };

    rsx! {
        Fold {
            test_id: "session-step",
            class: "border-t border-base-300",
            line: rsx! {
                span { class: "max-w-3/5 shrink-0 font-semibold wrap-anywhere", "{name}" }
                if let Some(argument) = argument {
                    span { class: "min-w-0 truncate font-mono text-xs opacity-70", "{argument}" }
                }
            },
            failure,
            div { class: "flex flex-col gap-2 px-3 pb-3", {details} }
        }
    }
}

#[component]
fn Fold(
    test_id: &'static str,
    class: &'static str,
    line: Element,
    failure: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        details { class,
            summary {
                "data-testid": test_id,
                class: "flex min-h-11 cursor-pointer items-center gap-2 px-3 py-2",
                span {
                    "aria-hidden": "true",
                    class: "transition-transform [[open]>summary>&]:rotate-90",
                    "›"
                }
                {line}
                if let Some(failure) = failure {
                    span { class: "ml-auto badge shrink-0 badge-soft badge-sm badge-error",
                        "{failure}"
                    }
                }
            }
            {children}
        }
    }
}

fn arguments_view(name: &str, arguments: &Value) -> Element {
    let text = |key: &str| arguments[key].as_str();

    match (name, text("path")) {
        ("bash", _) if let Some(command) = text("command") => {
            code_box("bg-base-200", &format!("$ {command}"))
        }
        ("read", Some(_)) if arguments["offset"].is_null() && arguments["limit"].is_null() => {
            rsx! {}
        }
        ("write", Some(_)) if let Some(content) = text("content") => {
            code_box("bg-success/15", content)
        }
        ("edit", Some(_)) if let Some(edits) = edits(arguments) => rsx! {
            for edit in edits {
                {code_box("bg-error/15", &edit.old)}
                {code_box("bg-success/15", &edit.new)}
            }
        },
        _ => code_box("bg-base-200", &format!("{arguments:#}")),
    }
}

fn code_box(background: &str, text: &str) -> Element {
    rsx! {
        pre { class: "max-h-96 overflow-y-auto rounded-field p-3 font-mono text-xs wrap-anywhere whitespace-pre-wrap {background}",
            "{text}"
        }
    }
}

#[derive(Debug, PartialEq)]
struct Edit {
    old: String,
    new: String,
}

// Pi stores the arguments as the model sent them, even if it had to repair them to run the call.
fn edits(arguments: &Value) -> Option<Vec<Edit>> {
    let parsed = arguments["edits"]
        .as_str()
        .and_then(|json| serde_json::from_str(json).ok());
    let listed = match parsed.as_ref().unwrap_or(&arguments["edits"]) {
        Value::Array(edits) => edits,
        edit @ Value::Object(_) => slice::from_ref(edit),
        _ => &[],
    };

    let mut edits: Vec<_> = listed.iter().map(edit).collect::<Option<_>>()?;
    edits.extend(edit(arguments));
    (!edits.is_empty()).then_some(edits)
}

fn edit(value: &Value) -> Option<Edit> {
    Some(Edit {
        old: value["oldText"].as_str()?.to_owned(),
        new: value["newText"].as_str()?.to_owned(),
    })
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
