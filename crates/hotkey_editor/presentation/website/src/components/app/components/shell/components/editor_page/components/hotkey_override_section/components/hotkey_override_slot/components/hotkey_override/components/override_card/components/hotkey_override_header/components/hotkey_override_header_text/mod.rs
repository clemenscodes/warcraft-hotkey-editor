pub mod components;
mod model;
mod view;

pub use view::HotkeyOverrideHeaderTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use components::ability_name::AbilityName;
use components::slot_object_code::SlotObjectCode;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyOverrideHeaderTextModel;

#[component]
pub fn HotkeyOverrideHeaderText(props: HotkeyOverrideHeaderTextView) -> Element {
    let model = HotkeyOverrideHeaderTextModel::from(&props);
    let HotkeyOverrideHeaderTextModel {
        name_text,
        object_identity,
    } = model;
    rsx! {
        div {
            class: CLASS,
            AbilityName {
                text: name_text,
            }
            SlotObjectCode {
                object_identity,
            }
        }
    }
}

assert_component!(HotkeyOverrideHeaderText);
