mod model;
mod view;

pub use view::ItemLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ItemLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ItemLabel(props: ItemLabelModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ItemLabel);
