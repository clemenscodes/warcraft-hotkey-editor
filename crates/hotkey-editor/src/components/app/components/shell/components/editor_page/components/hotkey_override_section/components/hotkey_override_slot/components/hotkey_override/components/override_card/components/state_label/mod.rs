mod model;
mod view;

pub use view::StateLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::StateLabelModel;

#[component]
pub fn StateLabel(props: StateLabelModel) -> Element {
    let Some(text) = props.text else {
        return rsx! {};
    };
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(StateLabel);
