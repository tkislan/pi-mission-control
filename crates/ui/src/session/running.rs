use dioxus::prelude::*;

#[component]
pub(crate) fn Running() -> Element {
    rsx! {
        span { class: "flex shrink-0 items-center gap-1.5 text-sm text-info",
            span { class: "size-2.5 rounded-full border-2" }
            "Running"
        }
    }
}
