pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::SearchDialogBodyView;

use crate::components::app::components::shell::components::category_scroll::CategoryScroll;
use components::input_bar::InputBar;
use components::scrim::Scrim;
use components::search_dialog_filters::SearchDialogFilters;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SearchDialogBodyModel;
use presentation::use_search_dialog_body;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchDialogBody(props: SearchDialogBodyView) -> Element {
    let model = SearchDialogBodyModel::from(&props);
    let SearchDialogBodyModel {} = model;
    let presentation = use_search_dialog_body();
    let search_value = presentation.search_value;
    let search_placeholder = presentation.search_placeholder;
    let input_handler = presentation.input_handler;
    let keydown_handler = presentation.keydown_handler;
    let clear_handler = presentation.clear_handler;
    let groups = presentation.groups;
    let panel_state = presentation.panel_state;
    let panel_mount_state = presentation.panel_mount_state;
    let panel_departure_state = presentation.panel_departure_state;
    let active_filter_count = presentation.active_filter_count;
    let toggle_panel_handler = presentation.toggle_panel_handler;
    let dismiss_panel_handler = presentation.dismiss_panel_handler;
    rsx! {
        div {
            class: CLASS,
            InputBar {
                value: search_value,
                placeholder: search_placeholder,
                input_handler,
                keydown_handler,
                clear_handler,
                active_filter_count,
                panel_state,
                toggle_panel_handler,
            }
            if panel_mount_state {
                SearchDialogFilters {
                    departure_state: panel_departure_state,
                }
            }
            CategoryScroll {
                groups,
            }
            if panel_mount_state {
                Scrim {
                    click_handler: dismiss_panel_handler,
                    departure_state: panel_departure_state,
                }
            }
        }
    }
}

assert_component!(SearchDialogBody);
