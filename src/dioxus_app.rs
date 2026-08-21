use dioxus::prelude::*;
use strum::IntoEnumIterator;

use crate::views::home::HomeView;
use crate::views::packman_archive::PackManArchivesView;
use crate::views::texture_archive::TextureArchiveView;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const STYLES_CSS: Asset = asset!("/assets/styles.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[derive(PartialEq, Clone, Copy, Default, strum::Display, strum::EnumIter)]
enum AppTabs {
    #[default]
    Home,
    #[strum(to_string = "Texture Archives")]
    TextureArchives,
    #[strum(to_string = "Graphical Archives")]
    GraphicalArchives,
    #[strum(to_string = "PackMan Archives")]
    PackManArchives,
    #[strum(to_string = "Text Files")]
    TextFiles,
}

#[component]
pub fn App() -> Element {
    let mut selected_tab = use_signal(|| AppTabs::default());

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: STYLES_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        div {
            // Tab bar
            class: "app-container",
            header { class: "navbar",
                for tab in AppTabs::iter() {
                    button {
                        class: if selected_tab() == tab { "nav-item active" } else { "nav-item" },
                        onclick: move |_| selected_tab.set(tab),
                        {tab.to_string()}
                    }
                }
            }

            // Tab views
            main {
                class: "flex flex-col p-6 gap-4",
                if selected_tab() == AppTabs::Home {
                    HomeView {}
                } else if selected_tab() == AppTabs::TextureArchives {
                    TextureArchiveView {}
                } else if selected_tab() == AppTabs::PackManArchives {
                    PackManArchivesView {}
                } else {
                    p {
                        class: "text-center italic text-2xs",
                        "This functionality is not implemented yet."
                    }
                }
            }
        }
    }
}
