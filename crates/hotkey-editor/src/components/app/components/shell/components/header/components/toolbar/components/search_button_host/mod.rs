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
    let onpointerdown = model.onpointerdown;
    let onclick = model.onclick;
    let open = model.open;
    let on_open_change = model.on_open_change;
    rsx! {
        div {
            class: CLASS,
            onpointerdown,
            SearchButton {
                expansion_state,
                onclick,
            }
            SearchDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(SearchButtonHost);
