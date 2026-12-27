mod model;
mod view;

pub use view::PlainMoveNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlainMoveNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlainMoveName(props: PlainMoveNameModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(PlainMoveName);
