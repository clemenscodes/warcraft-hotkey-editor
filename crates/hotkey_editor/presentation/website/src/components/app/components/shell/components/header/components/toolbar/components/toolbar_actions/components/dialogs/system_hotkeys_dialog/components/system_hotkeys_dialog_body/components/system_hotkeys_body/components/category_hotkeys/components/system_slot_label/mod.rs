mod model;
mod view;

pub use view::SystemSlotLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemSlotLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemSlotLabel(props: SystemSlotLabelView) -> Element {
    let model = SystemSlotLabelModel::from(&props);
    let text = model.text;
    rsx! {
        div {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(SystemSlotLabel);
