mod model;
mod view;

pub use view::AbilityNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::AbilityNameModel;

#[component]
pub fn AbilityName(props: AbilityNameView) -> Element {
    let model = AbilityNameModel::from(&props);
    let text = model.text;
    rsx! {
        h3 {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(AbilityName);
