mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::info_dialogs::info_dialog::data::FILENAME;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilenameText() -> Element {
    rsx! {
        div {
            class: CLASS,
            "{FILENAME}"
        }
    }
}

assert_component!(FilenameText);
