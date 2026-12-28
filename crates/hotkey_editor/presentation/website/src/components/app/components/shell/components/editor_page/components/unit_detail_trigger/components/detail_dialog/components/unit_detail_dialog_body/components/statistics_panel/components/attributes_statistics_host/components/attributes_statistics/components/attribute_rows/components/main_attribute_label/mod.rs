mod model;
mod view;

pub use view::MainAttributeLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MainAttributeLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MainAttributeLabel(props: MainAttributeLabelView) -> Element {
    let model = MainAttributeLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(MainAttributeLabel);
