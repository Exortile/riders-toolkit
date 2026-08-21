use crate::riders::texture_archive::TextureArchive;
use dioxus::prelude::*;

#[component]
pub fn TextureArchiveView() -> Element {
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
        div {
            class: "action-toolbar",
            button {
                class: "btn btn-secondary",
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
                "Open file..."
            }
            button {
                class: "btn btn-secondary",
                onclick: move |_| *archive.write() = Some(TextureArchive::new_empty()),
                span { class: "icon", "+" }
                "Create new"
            }
            button {
                class: "btn btn-secondary",
                disabled: "{!is_archive_exportable()}",
                span { class: "icon", "🔗" }
                "Export archive..."
            }
        }

        if archive.read().is_some() {
            div {
                class: "card path-card",
                span { class: "icon file-icon", "📄" }
                div {
                    class: "path-details",
                    span { class: "label", "Picked file:" }
                    code { class: "path-text", "{picked_file_path}" }
                }
                button { class: "icon-button copy-btn", title: "Copy path", "📋" }
            }

            div {
                class: "toggle-group",
                label {
                    class: "switch",
                    input {
                        r#type: "checkbox",
                        checked: "{is_without_model}",
                        onchange: move |evt| is_without_model.set(evt.value().parse().unwrap_or(false))
                    }
                    span { class: "slider" }
                }
                span { class: "toggle-label", "Is without a model" }
            }

            div {
                class: "card texture-section",
                div {
                    class: "section-header",
                    h2 { "Texture list:" }
                    div {
                        class: "section-actions",
                        button { class: "btn btn-small btn-secondary", "Add" }
                        button { class: "btn btn-small btn-secondary", "Extract all" }
                    }
                }

                div {
                    class: "texture-list",
                    TextureRow { id: 0, name: "snc", thumbnail: None }
                    TextureRow { id: 1, name: "snc_b", thumbnail: None }
                }
            }
        }
    }
}

#[component]
pub fn TextureRow(id: usize, name: String, thumbnail: Option<String>) -> Element {
    let mut is_menu_open = use_signal(|| false);

    rsx! {
        div {
            class: "texture-row",
            span { class: "row-index", "{id}." }

            div {
                class: "texture-preview",
                if let Some(src) = thumbnail {
                    img { src: "{src}", alt: "Texture preview" }
                } else {
                    div { class: "checkerboard-pattern" }
                }
            }

            div {
                class: "input-wrapper",
                input { class: "text-input", r#type: "text", value: "{name}" }
                span { class: "select-arrows", "⇅" }
            }

            div {
                class: "menu-container",
                button {
                    class: "icon-button menu-btn",
                    onclick: move |_| is_menu_open.toggle(),
                    "⋮"
                }

                if is_menu_open() {
                    div {
                        class: "dropdown-menu",
                        onclick: move |_| is_menu_open.set(false),
                        button {
                            class: "dropdown-item dropdown-item-destructive",
                            onclick: move |_| println!("Remove button"),
                            span { class: "icon", "🗑" }
                            "Remove"
                        }
                        button {
                            class: "dropdown-item",
                            span { class: "icon", "📄" }
                            "Duplicate"
                        }
                        button {
                            class: "dropdown-item",
                            span { class: "icon", "📁" }
                            "Move to..."
                        }
                    }
                }
            }
        }
    }
}
