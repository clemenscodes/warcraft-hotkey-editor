mod model;
mod view;

pub use view::ConflictSlotKeyView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictSlotKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictSlotKey(props: ConflictSlotKeyView) -> Element {
    let model = ConflictSlotKeyModel::from(&props);
    let label = model.label;
    rsx! {
        div {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(ConflictSlotKey);
