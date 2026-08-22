use crate::dioxus_elements::input_data::MouseButton;
use std::io::Cursor;

use crate::riders::gvr_texture::GVRTexture;
use crate::riders::texture_archive::TextureArchive;
use crate::util::{KeyGenSignal, UniqueKeyGenerator};
use dioxus::prelude::*;

#[derive(Clone)]
struct Texture {
    key: usize,
    gvr_tex: GVRTexture,
}

impl Texture {
    pub fn new(keygen: &mut UniqueKeyGenerator, tex: GVRTexture) -> Self {
        Self {
            key: keygen.next(),
            gvr_tex: tex,
        }
    }
}

#[derive(Clone)]
struct TextureArchiveState {
    archive: Signal<Option<TextureArchive>>,
    picked_file_path: Signal<String>,
    active_drag_index: Signal<Option<usize>>,
    textures: Signal<Vec<Texture>>,
    keygen: Signal<UniqueKeyGenerator>,
}

#[component]
pub fn TextureArchiveView() -> Element {
    let archive = use_signal(|| None);
    let picked_file_path = use_signal(|| "".into());
    let active_drag_index = use_signal(|| None::<usize>);
    let textures = use_signal(|| Vec::<Texture>::new());
    let mut keygen = use_signal(|| UniqueKeyGenerator::new());
    use_context_provider(|| TextureArchiveState {
        archive,
        picked_file_path,
        active_drag_index,
        textures,
        keygen,
    });

    let mut state = use_context::<TextureArchiveState>();

    let mut is_without_model = use_signal(|| false);

    let is_archive_exportable = use_memo(move || {
        let state = consume_context::<TextureArchiveState>();
        !state.textures.is_empty()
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

            state.textures.clear();
            for gvr_tex in &state.archive.read().as_ref().unwrap().textures {
                state
                    .textures
                    .push(Texture::new(&mut *keygen.write(), gvr_tex.clone()));
            }
        }
    };

    let create_new_empty = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        is_without_model.set(false);
        *state.archive.write() = Some(TextureArchive::new_empty());
        state.textures.clear();
        *state.picked_file_path.write() = "".into();
    };

    let mut sync_to_texture_archive = move || {
        state.archive.write().as_mut().unwrap().textures.clear();
        for tex in &*state.textures.read() {
            state
                .archive
                .write()
                .as_mut()
                .unwrap()
                .textures
                .push(tex.gvr_tex.clone());
        }
    };

    let export_archive = move |_| {
        let mut state = consume_context::<TextureArchiveState>();
        if let Some(rfd_path) = rfd::FileDialog::new().save_file() {
            state.archive.write().as_mut().unwrap().is_without_model = is_without_model();
            sync_to_texture_archive();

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
                        .textures
                        .push(Texture::new(&mut *keygen.write(), valid_tex));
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
        sync_to_texture_archive();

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
                title: "Opens a pre-existing GVR texture archive.",
                span { class: "icon", "📁" }
                "Open file..."
            }
            button {
                class: "btn btn-secondary",
                onclick: create_new_empty,
                title: "Makes a new empty texture archive, where you can start adding textures into.",
                span { class: "icon", "➕" }
                "Create new"
            }
            button {
                class: "btn btn-secondary",
                disabled: "{!is_archive_exportable()}",
                onclick: export_archive,
                title: "Exports all the given textures in the list as a GVR texture archive.",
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
                    span { class: "slider", title: "Whether or not this texture archive is associated with a 3D model or not." }
                }
                span { class: "toggle-label", "Is without a model" }
            }

            div {
                class: "card texture-section",

                onpointerup: move |_| state.active_drag_index.set(None),

                div {
                    class: "section-header",
                    h2 { "Texture list:" }
                    div {
                        class: "section-actions",
                        button {
                            class: "btn btn-small btn-secondary",
                            onclick: add_textures,
                            title: "Adds a new GVR texture(s) to the end of the texture list.",
                            "Add..."
                        }
                        button {
                            class: "btn btn-small btn-secondary",
                            onclick: move |_| {
                                state.textures.push(Texture::new(&mut *keygen.write(), GVRTexture::new_empty("empty".into())))
                            },
                            title: "Adds a new empty GVR texture to the end of the texture list. (this is kinda useless)",
                            "Add empty"
                        }
                        button {
                            class: "btn btn-small btn-secondary",
                            onclick: extract_all_textures,
                            title: "Extracts all the GVR textures in the current texture list into a folder.",
                            "Extract all..."
                        }
                    }
                }

                div {
                    class: "texture-list",
                    if state.textures.len() == 0 {
                        p {
                            class: "italic text-2xs",
                            "No textures in the list."
                        }
                    } else {
                        for tex in &*state.textures.read() {
                            TextureRow {
                                tex_key: tex.key,
                                id: texture_idx,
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
pub fn TextureRow(id: usize, tex_key: usize, thumbnail: Option<String>) -> Element {
    let mut is_menu_open = use_signal(|| false);
    let mut state = use_context::<TextureArchiveState>();
    let name = &state.textures.read()[id].gvr_tex.name;

    rsx! {
        div {
            key: "{tex_key}",
            class: if *state.active_drag_index.read() == Some(id) {
                "texture-row dragged"
            } else {
                if state.active_drag_index.read().is_some() {
                    "texture-row dragging"
                } else {
                    "texture-row"
                }
            },

            onpointerenter: move |_| {
                let mut drag_idx_ref = state.active_drag_index.write();
                if let Some(from) = *drag_idx_ref {
                    if from != id {
                        state.textures.write().swap(from, id);
                        *drag_idx_ref = Some(id);
                    }
                }
            },

            span {
                class: "drag-handle",
                style: "touch-action: none; cursor: grab;",
                onpointerdown: move |evt| {
                    if evt.trigger_button() == Some(MouseButton::Primary) {
                        state.active_drag_index.set(Some(id));
                    }
                },
                "⋮⋮"
            }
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
                input {
                    class: "text-input",
                    r#type: "text",
                    value: "{name}",
                    placeholder: "Texture name",
                    title: "Texture name",
                    oninput: move |e| state.textures.write()[id].gvr_tex.name = e.value(),
                }
            }

            div {
                class: "menu-container",
                button {
                    class: "icon-button menu-btn",
                    onclick: move |_| is_menu_open.toggle(),
                    title: "Options",
                    "⋮"
                }

                if is_menu_open() {
                    div {
                        class: "dropdown-menu",
                        onclick: move |_| is_menu_open.set(false),
                        button {
                            class: "dropdown-item dropdown-item-destructive",
                            onclick: move |_| {
                                state.textures.remove(id);
                            },
                            title: "Remove this texture from the texture list.",
                            span { class: "icon", "🗑" }
                            "Remove"
                        }
                        button {
                            class: "dropdown-item",
                            onclick: move |_| {
                                let mut cloned_tex = state.textures.read()[id].clone();
                                cloned_tex.gvr_tex.name += "_duplicate".into();
                                cloned_tex.key = state.keygen.next_key();
                                state.textures.insert(id + 1, cloned_tex);
                            },
                            title: "Duplicate this texture in the texture list. (copies the texture, adding \"_duplicate\" at the end of the name)",
                            span { class: "icon", "📄" }
                            "Duplicate"
                        }
                    }
                }
            }
        }
    }
}
