mod model;
mod view;

pub use view::UnitCardNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitCardNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitCardName(props: UnitCardNameView) -> Element {
    let model = UnitCardNameModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(UnitCardName);
