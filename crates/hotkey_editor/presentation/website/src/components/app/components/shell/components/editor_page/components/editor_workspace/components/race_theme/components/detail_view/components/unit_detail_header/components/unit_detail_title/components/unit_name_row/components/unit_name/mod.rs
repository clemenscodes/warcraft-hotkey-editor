mod model;
mod view;

pub use view::UnitNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitName(props: UnitNameView) -> Element {
    let model = UnitNameModel::from(&props);
    let text = model.text;
    rsx! {
        h2 {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(UnitName);
