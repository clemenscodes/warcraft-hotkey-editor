pub mod components;
mod model;
mod view;

pub use view::HotkeyOverrideHeaderTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use components::ability_name::AbilityName;
use components::slot_object_id::SlotObjectId;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyOverrideHeaderTextModel;

#[component]
pub fn HotkeyOverrideHeaderText(props: HotkeyOverrideHeaderTextModel) -> Element {
    let HotkeyOverrideHeaderTextModel {
        name_text,
        object_id,
    } = props;
    rsx! {
        div {
            class: CLASS,
            AbilityName {
                text: name_text,
            }
            SlotObjectId {
                object_id,
            }
        }
    }
}

assert_component!(HotkeyOverrideHeaderText);
