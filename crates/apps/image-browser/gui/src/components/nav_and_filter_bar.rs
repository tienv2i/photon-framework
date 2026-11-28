//! Unified Browser Address / View Header Bar & Inline `Ctrl+F` Filter Strip rendered
//! directly on the central Browser canvas surface (`pal.bg_canvas`) so Navigation, View
//! Controls, and Content Share ONE cohesive background without disjoint boxes.

use browser_protocol::{
    BrowserCommand, BrowserSortField, BrowserSortOrder, BrowserState, BrowserViewMode,
};
use comp_dir_scan::browser::{step_thumb_size, thumb_size_label};
use comp_egui_kit::{
    ButtonVariant, DesignTokens, Icon, active_palette, breadcrumbs_bar, button, filter_search_bar,
    sized_button, toolbar_icon_button, toolbar_separator_sized,
};
use comp_egui_viewport::SemanticCollector;
use egui::{Align, Frame, Layout, Margin, Pos2, RichText, Stroke, TextEdit, Ui, Vec2};

use super::top_bar::from_scan_thumb;
use super::views::to_scan_thumb_size;
use super::{BrowserMenuKind, BrowserUiIntent};

pub struct HeaderRenderOutcome {
    pub intents: Vec<BrowserUiIntent>,
    pub sort_anchor: Option<Pos2>,
}

fn sort_field_label(f: BrowserSortField) -> &'static str {
    match f {
        BrowserSortField::Name => "Name",
        BrowserSortField::Modified => "Modified",
        BrowserSortField::Size => "Size",
        BrowserSortField::Kind => "Type",
    }
}

#[allow(clippy::too_many_arguments)]
fn render_address_row(
    ui: &mut Ui,
    addr_w: f32,
    state: &BrowserState,
    path_editing: &mut bool,
    folder_input: &mut String,
    request_path_focus: &mut bool,
    intents: &mut Vec<BrowserUiIntent>,
    semantics: &mut SemanticCollector,
) {
    let can_up = state
        .current_folder
        .as_deref()
        .is_some_and(|p| std::path::Path::new(p).parent().is_some());
    ui.allocate_ui_with_layout(
        Vec2::new(addr_w, 26.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let open_r = toolbar_icon_button(
                ui,
                Icon::FolderOpen,
                false,
                true,
                "Open Folder (Ctrl+O)",
                24.0,
            );
            if open_r.clicked() {
                intents.push(BrowserUiIntent::OpenFolderDialogRequested);
            }
            semantics.record_response(
                "btn-open-folder",
                "button",
                "Open Folder (Ctrl+O)",
                &open_r,
                false,
                None,
            );

            let up_r = toolbar_icon_button(
                ui,
                Icon::ArrowUp,
                false,
                can_up,
                "Parent Folder (Alt+Up)",
                24.0,
            );
            if up_r.clicked() {
                intents.push(BrowserUiIntent::Domain(BrowserCommand::NavigateUp));
            }
            semantics.record_response(
                "btn-parent-dir",
                "button",
                "Parent Folder (Alt+Up)",
                &up_r,
                false,
                None,
            );

            if *path_editing || state.breadcrumbs.is_empty() {
                let input_w = (ui.available_width() - 62.0).max(80.0);
                let resp = ui.add(
                    TextEdit::singleline(folder_input)
                        .hint_text("/path/to/folder")
                        .desired_width(input_w),
                );
                if *request_path_focus {
                    resp.request_focus();
                    *request_path_focus = false;
                }
                if resp.changed() {
                    intents.push(BrowserUiIntent::FolderInputChanged(folder_input.clone()));
                }
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    intents.push(BrowserUiIntent::SubmitFolderInput);
                }
                if button(ui, "", Some(Icon::Check), ButtonVariant::Primary, true)
                    .on_hover_text("Go to folder (Enter)")
                    .clicked()
                {
                    intents.push(BrowserUiIntent::SubmitFolderInput);
                }
                if !state.breadcrumbs.is_empty()
                    && toolbar_icon_button(ui, Icon::Close, false, true, "Cancel (Esc)", 24.0)
                        .clicked()
                {
                    intents.push(BrowserUiIntent::TogglePathEdit(false));
                }
            } else {
                let labels: Vec<&str> = state.breadcrumbs.iter().map(|c| c.name.as_str()).collect();
                let outcome = breadcrumbs_bar(ui, &labels, true);
                if let Some(idx) = outcome.clicked_index
                    && let Some(crumb) = state.breadcrumbs.get(idx)
                {
                    intents.push(BrowserUiIntent::Domain(BrowserCommand::Navigate {
                        path: crumb.path.clone(),
                    }));
                }
                if outcome.edit_requested {
                    intents.push(BrowserUiIntent::TogglePathEdit(true));
                }
            }
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn render_header_controls(
    ui: &mut Ui,
    state: &BrowserState,
    filter_bar_open: bool,
    filter_query: &str,
    active_menu: &mut Option<BrowserMenuKind>,
    sort_anchor: &mut Option<Pos2>,
    intents: &mut Vec<BrowserUiIntent>,
    semantics: &mut SemanticCollector,
) {
    let pal = active_palette(ui.ctx());
    let has_folder = state.current_folder.is_some();
    let scan_sz = to_scan_thumb_size(state.thumb_size);
    let is_grid = state.view_mode == BrowserViewMode::Grid;

    ui.spacing_mut().item_spacing.x = 3.0;
    let filter_active = filter_bar_open || !filter_query.is_empty();
    let fr = toolbar_icon_button(
        ui,
        Icon::Search,
        filter_active,
        has_folder,
        "Filter Files (Ctrl+F)",
        24.0,
    );
    if fr.clicked() {
        intents.push(BrowserUiIntent::ToggleFilterBar);
    }
    semantics.record_response(
        "btn-filter",
        "button",
        "Filter Files (Ctrl+F)",
        &fr,
        filter_active,
        None,
    );

    let hr = toolbar_icon_button(
        ui,
        Icon::Eye,
        state.show_hidden,
        has_folder,
        "Show Hidden Files (Ctrl+H)",
        24.0,
    );
    if hr.clicked() {
        intents.push(BrowserUiIntent::Domain(BrowserCommand::SetShowHidden {
            show: !state.show_hidden,
        }));
    }
    semantics.record_response(
        "btn-show-hidden",
        "button",
        "Show Hidden Files (Ctrl+H)",
        &hr,
        state.show_hidden,
        None,
    );

    toolbar_separator_sized(ui, 6.0, 16.0);

    let sort_open = *active_menu == Some(BrowserMenuKind::Sort);
    let sort_lbl = format!("Sort: {}", sort_field_label(state.sort_field));
    let sr = sized_button(
        ui,
        &sort_lbl,
        None,
        if sort_open {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        },
        has_folder,
        24.0,
        7.0,
    )
    .on_hover_text("Sort Field & Direction");
    *sort_anchor = Some(Pos2::new(sr.rect.left(), sr.rect.bottom() + 4.0));
    if sr.clicked() {
        *active_menu = if sort_open {
            None
        } else {
            Some(BrowserMenuKind::Sort)
        };
    }
    semantics.record_response(
        "btn-sort",
        "button",
        "Sort Field",
        &sr,
        sort_open,
        Some(sort_field_label(state.sort_field).to_owned()),
    );

    let order_ic = if state.sort_order == BrowserSortOrder::Asc {
        Icon::SortAsc
    } else {
        Icon::SortDesc
    };
    let or = toolbar_icon_button(
        ui,
        order_ic,
        false,
        has_folder,
        "Toggle Ascending / Descending",
        24.0,
    );
    if or.clicked() {
        let next = if state.sort_order == BrowserSortOrder::Asc {
            BrowserSortOrder::Desc
        } else {
            BrowserSortOrder::Asc
        };
        intents.push(BrowserUiIntent::Domain(BrowserCommand::SetSortOrder {
            order: next,
        }));
    }
    semantics.record_response(
        "btn-sort-order",
        "button",
        "Toggle Sort Direction",
        &or,
        false,
        None,
    );

    if is_grid {
        toolbar_separator_sized(ui, 6.0, 16.0);
        let minus_r = toolbar_icon_button(
            ui,
            Icon::ZoomOut,
            false,
            step_thumb_size(scan_sz, -1).is_some(),
            "Smaller Thumbnails",
            24.0,
        );
        if minus_r.clicked()
            && let Some(prev) = step_thumb_size(scan_sz, -1)
        {
            intents.push(BrowserUiIntent::Domain(BrowserCommand::SetThumbSize {
                size: from_scan_thumb(prev),
            }));
        }
        semantics.record_response(
            "btn-thumb-smaller",
            "button",
            "Smaller Thumbnails",
            &minus_r,
            false,
            None,
        );

        ui.label(
            RichText::new(thumb_size_label(scan_sz))
                .size(DesignTokens::TEXT_CAPTION)
                .color(pal.text_secondary),
        );

        let plus_r = toolbar_icon_button(
            ui,
            Icon::ZoomIn,
            false,
            step_thumb_size(scan_sz, 1).is_some(),
            "Larger Thumbnails",
            24.0,
        );
        if plus_r.clicked()
            && let Some(next) = step_thumb_size(scan_sz, 1)
        {
            intents.push(BrowserUiIntent::Domain(BrowserCommand::SetThumbSize {
                size: from_scan_thumb(next),
            }));
        }
        semantics.record_response(
            "btn-thumb-larger",
            "button",
            "Larger Thumbnails",
            &plus_r,
            false,
            None,
        );
    }

    toolbar_separator_sized(ui, 6.0, 16.0);

    for (mode, ic, id, tip) in [
        (
            BrowserViewMode::Grid,
            Icon::ViewGrid,
            "btn-view-grid",
            "Grid View",
        ),
        (
            BrowserViewMode::List,
            Icon::ViewList,
            "btn-view-list",
            "List View",
        ),
        (
            BrowserViewMode::Details,
            Icon::ViewTable,
            "btn-view-details",
            "Details View",
        ),
    ] {
        let active = state.view_mode == mode;
        let r = toolbar_icon_button(ui, ic, active, true, tip, 24.0);
        if r.clicked() {
            intents.push(BrowserUiIntent::Domain(BrowserCommand::SetViewMode {
                mode,
            }));
        }
        semantics.record_response(id, "button", tip, &r, active, None);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_nav_and_filter_bar(
    ui: &mut Ui,
    state: &BrowserState,
    path_editing: &mut bool,
    folder_input: &mut String,
    request_path_focus: &mut bool,
    filter_bar_open: bool,
    filter_query: &mut String,
    filter_case_sensitive: &mut bool,
    filter_regex: &mut bool,
    request_filter_focus: &mut bool,
    shown_count: usize,
    total_count: usize,
    regex_error: bool,
    active_menu: &mut Option<BrowserMenuKind>,
    semantics: &mut SemanticCollector,
) -> HeaderRenderOutcome {
    let mut intents = Vec::new();
    let mut sort_anchor = None;
    let pal = active_palette(ui.ctx());
    let is_grid = state.view_mode == BrowserViewMode::Grid;

    let thumb_w = if is_grid { 84.0 } else { 0.0 };
    let right_controls_w = 24.0 * 2.0 + 96.0 + thumb_w + 24.0 * 3.0 + 48.0;

    let hdr_resp = Frame::NONE
        .inner_margin(Margin::symmetric(12, 7))
        .show(ui, |ui| {
            let total_w = ui.available_width();
            let two_row = total_w < right_controls_w + 220.0;

            if two_row {
                render_address_row(
                    ui,
                    total_w.max(120.0),
                    state,
                    path_editing,
                    folder_input,
                    request_path_focus,
                    &mut intents,
                    semantics,
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    render_header_controls(
                        ui,
                        state,
                        filter_bar_open,
                        filter_query,
                        active_menu,
                        &mut sort_anchor,
                        &mut intents,
                        semantics,
                    );
                });
            } else {
                ui.horizontal(|ui| {
                    let addr_w = (total_w - right_controls_w - 8.0).max(160.0);
                    render_address_row(
                        ui,
                        addr_w,
                        state,
                        path_editing,
                        folder_input,
                        request_path_focus,
                        &mut intents,
                        semantics,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(right_controls_w.min(ui.available_width()), 26.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                render_header_controls(
                                    ui,
                                    state,
                                    filter_bar_open,
                                    filter_query,
                                    active_menu,
                                    &mut sort_anchor,
                                    &mut intents,
                                    semantics,
                                );
                            },
                        );
                    });
                });
            }
        });

    let hr = hdr_resp.response.rect;
    ui.painter().line_segment(
        [
            Pos2::new(hr.left() + 1.0, hr.bottom()),
            Pos2::new(hr.right() - 1.0, hr.bottom()),
        ],
        Stroke::new(1.0, pal.border.gamma_multiply(0.75)),
    );

    if filter_bar_open {
        let count_text = if regex_error {
            "Invalid regex".to_owned()
        } else {
            format!("{shown_count} / {total_count}")
        };
        let req_f = *request_filter_focus;
        *request_filter_focus = false;
        let f_out = filter_search_bar(
            ui,
            "browser-filter",
            filter_query,
            filter_case_sensitive,
            filter_regex,
            &count_text,
            regex_error,
            req_f,
        );
        if f_out.changed {
            intents.push(BrowserUiIntent::FilterQueryChanged(filter_query.clone()));
        }
        if f_out.clear_or_close {
            intents.push(BrowserUiIntent::ClearOrCloseFilter);
        }
        let fr_y = ui.cursor().top();
        ui.painter().line_segment(
            [
                Pos2::new(hr.left() + 1.0, fr_y),
                Pos2::new(hr.right() - 1.0, fr_y),
            ],
            Stroke::new(1.0, pal.border.gamma_multiply(0.75)),
        );
    }

    HeaderRenderOutcome {
        intents,
        sort_anchor,
    }
}
