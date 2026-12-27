mod model;
mod view;

pub use view::RivalKeyView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RivalKeyModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn RivalKey(props: RivalKeyModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(RivalKey);
