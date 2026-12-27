mod model;
mod view;

pub use view::RivalUnitNameView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RivalUnitNameModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn RivalUnitName(props: RivalUnitNameModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(RivalUnitName);
