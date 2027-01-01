use dioxus::prelude::*;

#[component]
pub(super) fn Fold(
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
