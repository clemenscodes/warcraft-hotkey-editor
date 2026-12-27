mod model;
mod view;

pub use view::InfoPopoverBubbleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoPopoverBubbleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoPopoverBubble(props: InfoPopoverBubbleModel) -> Element {
    let text = props.text;
    let departure_state = props.departure_state;
    rsx! {
        span {
            class: CLASS,
            role: "tooltip",
            aria_hidden: departure_state,
            {text}
        }
    }
}

assert_component!(InfoPopoverBubble);
