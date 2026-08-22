use std::io::Cursor;

use crate::riders::gvr_texture::GVRTexture;
use crate::riders::texture_archive::TextureArchive;
use crate::util::{KeyGenSignal, UniqueKeyGenerator};
use dioxus::prelude::*;

#[derive(Clone)]
struct TextureArchiveState {
    archive: Signal<Option<TextureArchive>>,
    picked_file_path: Signal<String>,
}

#[component]
pub fn TextureArchiveView() -> Element {
    let archive = use_signal(|| None);
    let picked_file_path = use_signal(|| "".into());
    use_context_provider(|| TextureArchiveState {
        archive,
        picked_file_path,
    });
    let state = use_context::<TextureArchiveState>();

    let mut keygen = use_signal(|| UniqueKeyGenerator::new());

    let mut is_without_model = use_signal(|| false);

    let is_archive_exportable = use_memo(move || {
        let state = consume_context::<TextureArchiveState>();
        let arc = state.archive.read();
        if let Some(arc) = arc.as_ref() {
            !arc.textures.is_empty()
        } else {
            false
        }
    });

    let mut texture_idx = 0usize;

    let open_file = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            let path_string = path.display().to_string();
            let mut tex_archive = TextureArchive::new(path_string.clone());
            if let Err(err_str) = tex_archive {
                eprintln!("couldn't open texture archive: {err_str}");
                return;
            }

            if let Err(err_str) = tex_archive.as_mut().unwrap().read() {
                eprintln!("couldn't read texture archive: {err_str}");
                return;
            }

            is_without_model.set(tex_archive.as_ref().unwrap().is_without_model);
            *state.picked_file_path.write() = path_string;
            *state.archive.write() = Some(tex_archive.unwrap());
        }
    };

    let create_new_empty = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        is_without_model.set(false);
        *state.archive.write() = Some(TextureArchive::new_empty());
        *state.picked_file_path.write() = "".into();
    };

    let export_archive = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        if let Some(rfd_path) = rfd::FileDialog::new().save_file() {
            state.archive.write().as_mut().unwrap().is_without_model = is_without_model();
            if state
                .archive
                .as_ref()
                .unwrap()
                .export(&rfd_path.display().to_string())
                .is_ok()
            {
                println!("Texture archive exported successfully!");
            } else {
                eprintln!("Texture archive export failed.");
            }
        }
    };

    let add_textures = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        if let Some(files) = rfd::FileDialog::new().pick_files() {
            let mut broken_file: Option<String> = None;

            for file in files {
                let path = file.display().to_string();
                let mut cursor = Cursor::new(std::fs::read(&path).unwrap());
                let texture = GVRTexture::new_from_cursor(
                    file.file_stem()
                        .unwrap()
                        .to_os_string()
                        .into_string()
                        .unwrap(),
                    &mut cursor,
                );

                if let Ok(valid_tex) = texture {
                    state
                        .archive
                        .write()
                        .as_mut()
                        .unwrap()
                        .textures
                        .push(valid_tex);
                } else {
                    broken_file = Some(
                        file.file_name()
                            .unwrap()
                            .to_os_string()
                            .into_string()
                            .unwrap(),
                    );
                    break;
                }
            }

            if let Some(file) = broken_file {
                eprintln!("File {file} is not a valid GVR texture.");
            } else {
                println!("Texture(s) added succesfully!");
            }
        }
    };

    let extract_all_textures = move |_| {
        let state = consume_context::<TextureArchiveState>();
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            if let Err(err) = state.archive.read().as_ref().unwrap().extract_all(&folder) {
                eprintln!("error: {err}");
            } else {
                let f = folder.display();
                println!("Textures extracted successfully to: {f}");
            }
        }
    };

    rsx! {
        div {
            class: "action-toolbar",
            button {
                class: "btn btn-secondary",
                onclick: open_file,
                span { class: "icon", "📁" }
                "Open file..."
            }
            button {
                class: "btn btn-secondary",
                onclick: create_new_empty,
                span { class: "icon", "+" }
                "Create new"
            }
            button {
                class: "btn btn-secondary",
                disabled: "{!is_archive_exportable()}",
                onclick: export_archive,
                span { class: "icon", "🔗" }
                "Export archive..."
            }
        }

        if state.archive.as_ref().is_some() {
            div {
                class: "card path-card",
                span { class: "icon file-icon", "📄" }
                div {
                    class: "path-details",
                    span { class: "label", "Picked file:" }
                    code { class: "path-text", "{state.picked_file_path}" }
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
                        button {
                            class: "btn btn-small btn-secondary",
                            onclick: add_textures,
                            "Add"
                        }
                        button {
                            class: "btn btn-small btn-secondary",
                            onclick: extract_all_textures,
                            "Extract all"
                        }
                    }
                }

                div {
                    class: "texture-list",
                    if state.archive.as_ref().unwrap().textures.len() == 0 {
                        p {
                            class: "italic text-2xs",
                            "No textures in the list."
                        }
                    } else {
                        for tex in &state.archive.as_ref().unwrap().textures {
                            TextureRow {
                                key: "{keygen.next_key()}",
                                id: texture_idx,
                                name: tex.name.clone(),
                                thumbnail: None
                            }
                            { texture_idx += 1; }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TextureRow(id: usize, name: String, thumbnail: Option<String>) -> Element {
    let mut is_menu_open = use_signal(|| false);
    let mut state = use_context::<TextureArchiveState>();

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
                            onclick: move |_| {
                                state.archive.write().as_mut().unwrap().textures.remove(id);
                            },
                            span { class: "icon", "🗑" }
                            "Remove"
                        }
                        button {
                            class: "dropdown-item",
                            onclick: move |_| {
                                let mut cloned_tex = state.archive.read().as_ref().unwrap().textures[id].clone();
                                cloned_tex.name = cloned_tex.name + "_duplicate".into();
                                state.archive.write().as_mut().unwrap().textures.insert(id + 1, cloned_tex);
                            },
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
