mod model;
mod view;

pub use view::PlainMoveNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlainMoveNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlainMoveName(props: PlainMoveNameView) -> Element {
    let model = PlainMoveNameModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(PlainMoveName);
