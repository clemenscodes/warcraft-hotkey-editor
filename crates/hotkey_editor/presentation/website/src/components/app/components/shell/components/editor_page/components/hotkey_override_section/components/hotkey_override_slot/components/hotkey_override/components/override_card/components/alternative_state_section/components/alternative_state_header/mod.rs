pub mod components;
mod model;
mod view;

pub use view::AlternativeStateHeaderView;
mod style;

use components::alternative_state_header_label_column::AlternativeStateHeaderLabelColumn;
use components::state_controls::StateControls;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AlternativeStateHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AlternativeStateHeader(props: AlternativeStateHeaderView) -> Element {
    let model = AlternativeStateHeaderModel::from(&props);
    let AlternativeStateHeaderModel {
        alternative_name_text,
        hotkey_label,
        edit_state,
        special_state,
        position_click_handler,
        hotkey_activate_handler,
    } = model;
    rsx! {
        div {
            class: CLASS,
            AlternativeStateHeaderLabelColumn {
                text: alternative_name_text,
            }
            StateControls {
                        hotkey_label,
                edit_state,
                special_state,
                position_click_handler,
                hotkey_activate_handler,
            }
        }
    }
}

assert_component!(AlternativeStateHeader);
