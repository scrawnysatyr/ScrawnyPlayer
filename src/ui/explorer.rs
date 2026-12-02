use crate::model::FolderNode;
use crate::ui::PlayerState;
use dioxus::prelude::*;
use std::path::PathBuf;

#[component]
pub fn FolderExplorer(mut state: Signal<PlayerState>) -> Element {
    let s = state.read();
    let trees = s.folder_trees.clone();
    drop(s);

    rsx! {
        aside { class: "sidebar",
            div { class: "sidebar-header",
                span { class: "brand-title",
                    "Scrawny"
                    span { class: "brand-accent", "Player" }
                }
                button {
                    class: "btn-primary",
                    onclick: move |_| {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            state.write().add_root_folder(folder);
                        }
                    },
                    "+ Folder"
                }
            }
            div { class: "sidebar-tree",
                if trees.is_empty() {
                    div { class: "empty-state", "Add a music folder to start listening." }
                } else {
                    for root in trees {
                        FolderBranch {
                            state,
                            node: root,
                            depth: 0,
                            is_root: true,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FolderBranch(
    mut state: Signal<PlayerState>,
    node: FolderNode,
    depth: usize,
    is_root: bool,
) -> Element {
    let s = state.read();
    let is_expanded = s.expanded_folders.contains(&node.path);
    let is_active = s.active_folder.as_ref() == Some(&node.path);
    drop(s);

    let has_children = !node.children.is_empty();
    let pad_left = 8 + depth * 14;
    let row_class = if is_active { "tree-row active" } else { "tree-row" };
    let path_select = node.path.clone();
    let path_toggle = node.path.clone();
    let path_remove = node.path.clone();

    rsx! {
        div {
            div {
                class: "{row_class}",
                style: "padding-left: {pad_left}px;",
                onclick: move |_| {
                    state.write().select_folder(path_select.clone());
                },
                span {
                    class: "tree-toggle",
                    onclick: move |evt| {
                        evt.stop_propagation();
                        if has_children {
                            let mut st = state.write();
                            if !st.expanded_folders.remove(&path_toggle) {
                                st.expanded_folders.insert(path_toggle.clone());
                            }
                        }
                    },
                    if has_children {
                        if is_expanded { "▾" } else { "▸" }
                    } else {
                        "•"
                    }
                }
                span { class: "tree-label", "{node.name}" }
                if is_root {
                    button {
                        class: "tree-remove",
                        title: "Remove folder",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            state.write().remove_root_folder(&path_remove);
                        },
                        "×"
                    }
                }
            }
            if has_children && is_expanded {
                for child in node.children {
                    FolderBranch {
                        state,
                        node: child,
                        depth: depth + 1,
                        is_root: false,
                    }
                }
            }
        }
    }
}
