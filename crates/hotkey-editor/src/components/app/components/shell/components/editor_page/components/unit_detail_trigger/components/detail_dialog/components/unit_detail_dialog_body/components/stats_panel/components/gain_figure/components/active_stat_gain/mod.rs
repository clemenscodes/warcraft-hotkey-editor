mod model;
mod view;

pub use view::ActiveStatGainView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveStatGainModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveStatGain(props: ActiveStatGainModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ActiveStatGain);
