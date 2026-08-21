use dioxus::prelude::*;

use crate::util::KeyGenSignal;
use crate::util::UniqueKeyGenerator;

#[derive(Clone, PartialEq)]
struct PackFile {
    id: usize,
    size_hex: String,
}

#[derive(Clone, PartialEq)]
struct PackFolder {
    id: usize,
    folder_id: String,
    files: Vec<PackFile>,
    is_expanded: bool,
}

#[component]
pub fn PackManArchivesView() -> Element {
    let mut folder_keygen = use_signal(|| UniqueKeyGenerator::new());
    let mut file_keygen = use_signal(|| UniqueKeyGenerator::new());

    let mut folders = use_signal(|| {
        vec![
            PackFolder {
                id: folder_keygen.next_key(),
                folder_id: "41000".to_string(),
                files: vec![],
                is_expanded: false,
            },
            PackFolder {
                id: folder_keygen.next_key(),
                folder_id: "41100".to_string(),
                files: vec![
                    PackFile {
                        id: file_keygen.next_key(),
                        size_hex: "0x19780".to_string(),
                    },
                    PackFile {
                        id: file_keygen.next_key(),
                        size_hex: "0x8060".to_string(),
                    },
                ],
                is_expanded: true,
            },
            PackFolder {
                id: folder_keygen.next_key(),
                folder_id: "41200".to_string(),
                files: vec![],
                is_expanded: false,
            },
            PackFolder {
                id: folder_keygen.next_key(),
                folder_id: "41300".to_string(),
                files: vec![],
                is_expanded: false,
            },
        ]
    });

    rsx! {
        div {
            class: "packman-container",
            div {
                class: "action-toolbar",
                button {
                    class: "btn btn-secondary",
                    span { class: "icon", "📁" }
                    "Open file..."
                }
                button {
                    class: "btn btn-secondary",
                    span { class: "icon", "➕" }
                    "Create new"
                }
                button {
                    class: "btn btn-secondary",
                    span { class: "icon", "🔗" }
                    "Export archive..."
                }
            }

            div {
                class: "card folder-meta-card",
                div {
                    class: "folder-count-badge",
                    span { class: "label", "Folder count:" }
                    span { class: "count-value", "{folders.read().len()}" }
                }
                button {
                    class: "btn btn-primary btn-small",
                    onclick: move |_| {
                        let new_id = folder_keygen.next_key();
                        println!("new_id: {new_id}");
                        folders.write().push(PackFolder {
                            id: new_id,
                            folder_id: "0".into(),
                            files: vec![],
                            is_expanded: true,
                        });
                    },
                    span { class: "icon", "➕" }
                    "Add folder"
                }
            }

            div {
                class: "card tree-card",
                div {
                    class: "folder-tree",
                    for (index, folder) in folders.read().clone().into_iter().enumerate() {
                        FolderNode {
                            key: "{folder.id}",
                            idx: index,
                            folder: folder,
                            on_toggle: move |_| {
                                let cur_is_expanded = folders.read()[index].is_expanded;
                                folders.write()[index].is_expanded = !cur_is_expanded;
                            },
                            on_remove: move |_| {
                                folders.write().remove(index);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FolderNode(
    idx: usize,
    folder: PackFolder,
    on_toggle: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let mut folder_id_str = use_signal(|| folder.folder_id.clone());
    let mut file_idx = 0usize;

    rsx! {
        div {
            class: if folder.is_expanded { "folder-node expanded" } else { "folder-node" },
            div {
                class: "folder-header",
                onclick: move |_| on_toggle.call(()),

                span {
                    class: "chevron-icon",
                    if folder.is_expanded { "▾" } else { "▸" }
                }
                span { class: "folder-icon", "📁" }
                span { class: "folder-title", "Folder {idx}" }
            }

            if folder.is_expanded {
                div {
                    class: "folder-body",
                    div {
                        class: "folder-meta-row",
                        div {
                            class: "input-group",
                            label { "ID:" }
                            input {
                                class: "text-input hex-input",
                                r#type: "text",
                                value: "{folder_id_str}",
                                oninput: move |evt| folder_id_str.set(evt.value())
                            }
                        }

                        div {
                            class: "button-group",
                            button {
                                class: "btn btn-small btn-secondary",
                                span { class: "icon", "📄" }
                                "Add files..."
                            }
                            button {
                                class: "btn btn-small btn-secondary",
                                span { class: "icon", "➕" }
                                "Add empty file..."
                            }
                            button {
                                class: "btn btn-small btn-danger",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    on_remove.call(());
                                },
                                span { class: "icon", "🗑" }
                                "Remove folder"
                            }
                        }
                    }

                    if !folder.files.is_empty() {
                        div {
                            class: "file-list",
                            for file in &folder.files {
                                FileRow { key: "{file.id}", idx: file_idx, file: file.clone() }
                                { file_idx += 1; }
                            }
                        }
                    } else {
                        div { class: "empty-drop-zone", "No files in folder" }
                    }
                }
            }
        }
    }
}

#[component]
fn FileRow(idx: usize, file: PackFile) -> Element {
    rsx! {
        div {
            class: "file-row",
            div {
                class: "file-info",
                span { class: "file-icon", "📄" }
                span { class: "file-name", "File {idx}:" }
                span { class: "file-size-tag", "Size: {file.size_hex}" }
            }

            div {
                class: "file-actions",
                button { class: "btn btn-tiny btn-secondary", "Replace" }
                button { class: "btn btn-tiny btn-secondary", "Clear" }
                button { class: "btn btn-tiny btn-danger-soft", "Remove" }
            }
        }
    }
}
