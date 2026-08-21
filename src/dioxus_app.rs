use dioxus::prelude::*;
use strum::IntoEnumIterator;

use crate::riders::texture_archive::TextureArchive;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const STYLES_CSS: Asset = asset!("/assets/styles.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

static CLOSE_ALL_MENUS_SIGNAL: GlobalSignal<usize> = Signal::global(|| 0usize);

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

        div { class: "app-container",
            onclick: move |_| {
                CLOSE_ALL_MENUS_SIGNAL.write();
            },

            // Tab bar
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
            main { class: "flex flex-col p-6 gap-4",
                if selected_tab() == AppTabs::Home {
                    HomeView {}
                } else if selected_tab() == AppTabs::TextureArchives {
                    TextureArchiveView {}
                }
            }
        }
    }
}

#[component]
fn HomeView() -> Element {
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    rsx! {
        h1 {
            class: "text-4xl text-center",
            "Riders Toolkit"
        }
        a {
            class: "text-center",
            {version}
        }
    }
}

#[component]
fn TextureArchiveView() -> Element {
    let mut is_without_model = use_signal(|| false);

    let mut archive = use_signal(|| None::<TextureArchive>);
    let mut picked_file_path = use_signal(|| String::default());
    let is_archive_exportable = use_memo(move || {
        if let Some(arc) = archive.read().as_ref() {
            !arc.textures.is_empty()
        } else {
            false
        }
    });

    rsx! {
        div { class: "action-toolbar",
            button { class: "btn btn-secondary",
                onclick: move |_| {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        *picked_file_path.write() = path.display().to_string();

                        let mut tex_archive = TextureArchive::new(picked_file_path.read().clone());
                        if let Err(err_str) = tex_archive {
                            eprintln!("couldn't open texture archive: {err_str}");
                            return;
                        }

                        if let Err(err_str) = tex_archive.as_mut().unwrap().read() {
                            eprintln!("couldn't read texture archive: {err_str}");
                            return;
                        }

                        *archive.write() = Some(tex_archive.unwrap());
                    }
                },
                span { class: "icon", "📁" }
                "Open"
            }
            button { class: "btn btn-secondary",
                onclick: move |_| *archive.write() = Some(TextureArchive::new_empty()),
                span { class: "icon", "+" }
                "Create New"
            }
            button { class: "btn btn-secondary",
                disabled: "{!is_archive_exportable()}",
                span { class: "icon", "🔗" }
                "Export"
            }
        }

        if archive.read().is_some() {
            div { class: "card path-card",
                span { class: "icon file-icon", "📄" }
                div { class: "path-details",
                    span { class: "label", "Picked file:" }
                    code { class: "path-text", "{picked_file_path}" }
                }
                button { class: "icon-button copy-btn", title: "Copy path", "📋" }
            }

            div { class: "toggle-group",
                label { class: "switch",
                    input {
                        r#type: "checkbox",
                        checked: "{is_without_model}",
                        onchange: move |evt| is_without_model.set(evt.value().parse().unwrap_or(false))
                    }
                    span { class: "slider" }
                }
                span { class: "toggle-label", "Is without a model" }
            }

            div { class: "card texture-section",
                div { class: "section-header",
                    h2 { "Texture list:" }
                    div { class: "section-actions",
                        button { class: "btn btn-small btn-secondary", "Add" }
                        button { class: "btn btn-small btn-secondary", "Extract all" }
                    }
                }

                div { class: "texture-list",
                    TextureRow { id: 0, name: "snc", thumbnail: None }
                    TextureRow { id: 1, name: "snc_b", thumbnail: None }
                }
            }
        }
    }
}

#[component]
pub fn TextureRow(id: usize, name: String, thumbnail: Option<String>) -> Element {
    let mut menu_open = use_signal(|| false);

    rsx! {
        div { class: "texture-row",
            span { class: "row-index", "{id}." }

            div { class: "texture-preview",
                if let Some(src) = thumbnail {
                    img { src: "{src}", alt: "Texture preview" }
                } else {
                    div { class: "checkerboard-pattern" }
                }
            }

            div { class: "input-wrapper",
                input { class: "text-input", r#type: "text", value: "{name}" }
                span { class: "select-arrows", "⇅" }
            }

            div { class: "menu-container",
                button {
                    class: "icon-button menu-btn",
                    onclick: move |_| menu_open.set(!menu_open()),
                    "⋮"
                }

                if menu_open() {
                    div {
                        class: "menu-backdrop",
                        onclick: move |_| menu_open.set(false)
                    }

                    div { class: "dropdown-menu",
                        button { class: "dropdown-item dropdown-item-destructive",
                            span { class: "icon", "🗑" }
                            "Remove"
                        }
                        button { class: "dropdown-item",
                            span { class: "icon", "📄" }
                            "Duplicate"
                        }
                        button { class: "dropdown-item",
                            span { class: "icon", "📁" }
                            "Move to..."
                        }
                    }
                }
            }
        }
    }
}
