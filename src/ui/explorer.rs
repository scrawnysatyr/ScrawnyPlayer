use crate::model::FolderNode;
use crate::ui::ScrawnyPlayerView;
use crate::ui::theme;
use gpui::*;
use std::path::PathBuf;

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let mut tree_rows = Vec::new();
    for (idx, tree) in view.folder_trees.iter().enumerate() {
        collect_folder_rows(view, tree, 0, Some(idx), &mut tree_rows, cx);
    }

    div()
        .id("explorer-panel")
        .flex()
        .flex_col()
        .w(px(240.0))
        .h_full()
        .bg(rgb(theme::SURFACE_DARK))
        .border_r_1()
        .border_color(rgb(theme::BORDER_DARK))
        .p(px(10.0))
        .gap(px(8.0))
        .drag_over::<ExternalPaths>(|style, _, _, _| {
            style
                .bg(rgb(theme::ACTIVE_TINT))
                .border_color(rgb(theme::ACCENT_ORANGE))
        })
        .on_drop(cx.listener(|view, paths: &ExternalPaths, _window, cx| {
            let mut added = false;
            for path in paths.paths() {
                if path.is_dir() {
                    view.add_root_folder(path.clone());
                    added = true;
                }
            }
            if added {
                cx.notify();
            }
        }))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .pb(px(6.0))
                .border_b_1()
                .border_color(rgb(theme::BORDER_DARK))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child("Explorer"),
                )
                .child(
                    div()
                        .id("add-folder-btn")
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(theme::RADIUS_CONTROL))
                        .bg(rgb(theme::ELEVATED_DARK))
                        .border_1()
                        .border_color(rgb(theme::BORDER_DARK))
                        .hover(|s| {
                            s.bg(rgb(theme::ACTIVE_TINT))
                                .border_color(rgb(theme::ACCENT_ORANGE))
                        })
                        .cursor_pointer()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child(
                            svg()
                                .path("icons/folder-plus.svg")
                                .size(px(12.0))
                                .text_color(rgb(theme::ACCENT_ORANGE)),
                        )
                        .child("Folder")
                        .on_click(cx.listener(|_view, _ev, _window, cx| {
                            let rx = cx.prompt_for_paths(PathPromptOptions {
                                files: false,
                                directories: true,
                                multiple: true,
                                prompt: None,
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(Some(paths))) = rx.await {
                                    let _ = this.update(cx, |view, cx| {
                                        for path in paths {
                                            if path.is_dir() {
                                                view.add_root_folder(path);
                                            }
                                        }
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                ),
        )
        .child(if tree_rows.is_empty() {
            div()
                .pt(px(12.0))
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("No folders added.\nClick '+ Folder' or drag & drop a folder here.")
                .into_any_element()
        } else {
            div()
                .id("explorer-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(2.0))
                .children(tree_rows)
                .into_any_element()
        })
}

fn collect_folder_rows(
    view: &ScrawnyPlayerView,
    node: &FolderNode,
    depth: usize,
    root_idx: Option<usize>,
    out: &mut Vec<AnyElement>,
    cx: &mut Context<ScrawnyPlayerView>,
) {
    let is_active = view.active_folder.as_ref() == Some(&node.path);
    let has_children = !node.children.is_empty();
    let is_expanded = view.expanded_folders.contains(&node.path);
    let indent = (depth as f32) * 14.0;
    let path_for_select: PathBuf = node.path.clone();
    let path_for_toggle: PathBuf = node.path.clone();
    let path_for_remove: PathBuf = node.path.clone();
    let path_for_ctx: PathBuf = node.path.clone();
    let row_id = SharedString::from(format!("folder-row-{}", node.path.display()));

    let mut row = div()
        .id(row_id)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .pl(px(6.0 + indent))
        .pr(px(6.0))
        .py(px(5.0))
        .rounded(px(theme::RADIUS_CONTROL))
        .cursor_pointer()
        .bg(if is_active {
            rgb(theme::ACTIVE_TINT)
        } else {
            rgba(0x00000000)
        })
        .border_1()
        .border_color(if is_active {
            rgb(theme::ACCENT_ORANGE)
        } else {
            rgba(0x00000000)
        })
        .hover(|s| {
            if is_active {
                s
            } else {
                s.bg(rgb(theme::HOVER_DARK))
            }
        })
        .on_click(cx.listener(move |view, _ev, _window, cx| {
            view.context_menu_folder = None;
            view.select_folder(path_for_select.clone());
            cx.notify();
        }))
        .on_mouse_down(MouseButton::Right, cx.listener(move |view, ev: &MouseDownEvent, _window, cx| {
            cx.stop_propagation();
            view.context_menu_folder = Some((path_for_ctx.clone(), root_idx.is_some(), ev.position));
            cx.notify();
        }));

    let left = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .min_w_0()
        .flex_1()
        .child(if has_children {
            let toggle_id = SharedString::from(format!("toggle-{}", node.path.display()));
            div()
                .id(toggle_id)
                .w(px(14.0))
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .child(if is_expanded { "▾" } else { "▸" })
                .on_click(cx.listener(move |view, _ev, _window, cx| {
                    cx.stop_propagation();
                    if view.expanded_folders.contains(&path_for_toggle) {
                        view.expanded_folders.remove(&path_for_toggle);
                    } else {
                        view.expanded_folders.insert(path_for_toggle.clone());
                    }
                    cx.notify();
                }))
                .into_any_element()
        } else {
            div().w(px(14.0)).into_any_element()
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .child(
                    svg()
                        .path("icons/folder2-open.svg")
                        .size(px(12.0))
                        .text_color(if is_active {
                            rgb(theme::ACCENT_ORANGE_BRIGHT)
                        } else {
                            rgb(theme::TEXT_MUTED)
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(if is_active {
                            rgb(theme::ACCENT_ORANGE_BRIGHT)
                        } else {
                            rgb(theme::TEXT_SECONDARY)
                        })
                        .truncate()
                        .child(node.name.clone()),
                ),
        );

    row = row.child(left);

    if let Some(r_idx) = root_idx {
        let rm_id = SharedString::from(format!("rm-root-{}", r_idx));
        row = row.child(
            div()
                .id(rm_id)
                .px(px(4.0))
                .rounded(px(theme::RADIUS_CONTROL))
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .hover(|s| {
                    s.text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                        .bg(rgb(theme::ELEVATED_DARK))
                })
                .child("×")
                .on_click(cx.listener(move |view, _ev, _window, cx| {
                    cx.stop_propagation();
                    view.remove_root_folder(&path_for_remove);
                    cx.notify();
                })),
        );
    }

    out.push(row.into_any_element());

    if has_children && is_expanded {
        for child in &node.children {
            collect_folder_rows(view, child, depth + 1, None, out, cx);
        }
    }
}
