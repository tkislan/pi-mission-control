use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub fn NewTerminal(host: ReadSignal<String>) -> Element {
    use_future(move || async move {
        let id = document::eval("return Math.random().toString(36).slice(2, 6)").join::<String>();
        let id = id.await.expect("a string");
        navigator().replace(Route::Terminal { host: host(), id });
    });

    rsx! {}
}
