pub mod components;
mod model;
mod view;

pub use view::AlternativeStateSectionView;
mod style;

use components::alternative_state_header::AlternativeStateHeader;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AlternativeStateSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AlternativeStateSection(props: AlternativeStateSectionView) -> Element {
    let model = AlternativeStateSectionModel::from(&props);
    let AlternativeStateSectionModel {
        alternative_name_text,
        alternative_control_visibility,
        alternative_hotkey_label,
        alternative_hotkey_edit_state,
        alternative_token_specialty,
        position_click_handler,
        hotkey_activate_handler,
    } = model;
    if !alternative_control_visibility {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
            AlternativeStateHeader {
                alternative_name_text,
                hotkey_label: alternative_hotkey_label,
                edit_state: alternative_hotkey_edit_state,
                special_state: alternative_token_specialty,
                position_click_handler,
                hotkey_activate_handler,
            }
        }
    }
}

assert_component!(AlternativeStateSection);
