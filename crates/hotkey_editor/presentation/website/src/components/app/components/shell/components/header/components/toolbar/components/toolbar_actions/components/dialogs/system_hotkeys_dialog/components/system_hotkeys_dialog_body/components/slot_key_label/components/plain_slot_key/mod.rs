mod model;
mod view;

pub use view::PlainSlotKeyView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlainSlotKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlainSlotKey(props: PlainSlotKeyView) -> Element {
    let model = PlainSlotKeyModel::from(&props);
    let label = model.label;
    rsx! {
        div {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(PlainSlotKey);
