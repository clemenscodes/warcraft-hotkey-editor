mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InventoryEmptySlot() -> Element {
    rsx! {
        div {
            class: CLASS,
            "—"
        }
    }
}

assert_component!(InventoryEmptySlot);
