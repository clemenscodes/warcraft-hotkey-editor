mod model;
mod view;

pub use view::InformationPopoverBubbleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InformationPopoverBubbleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InformationPopoverBubble(props: InformationPopoverBubbleView) -> Element {
    let model = InformationPopoverBubbleModel::from(&props);
    let text = model.text;
    let departure_state = model.departure_state;
    rsx! {
        span {
            class: CLASS,
            role: "tooltip",
            aria_hidden: departure_state,
            {text}
        }
    }
}

assert_component!(InformationPopoverBubble);
