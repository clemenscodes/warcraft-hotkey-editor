pub mod components;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::search_dialog::SearchDialog;
use components::search_button::SearchButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_search_button;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchButtonHost() -> Element {
    let model = use_search_button();
    let expansion_state = model.expansion_state;
    let pointer_down_handler = model.pointer_down_handler;
    let click_handler = model.click_handler;
    let open_state = model.open_state;
    let open_change_handler = model.open_change_handler;
    rsx! {
        div {
            class: CLASS,
            onpointerdown: pointer_down_handler,
            SearchButton {
                expansion_state,
                click_handler,
            }
            SearchDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(SearchButtonHost);
