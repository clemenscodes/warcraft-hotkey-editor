mod model;
mod view;

pub use view::DisclaimerTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DisclaimerTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DisclaimerText(props: DisclaimerTextModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(DisclaimerText);
