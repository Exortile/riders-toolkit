use dioxus::prelude::*;

#[component]
pub fn HomeView() -> Element {
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    rsx! {
        h1 {
            class: "text-4xl text-center",
            "Riders Toolkit"
        }
        p {
            class: "text-center",
            {version}
        }
    }
}
