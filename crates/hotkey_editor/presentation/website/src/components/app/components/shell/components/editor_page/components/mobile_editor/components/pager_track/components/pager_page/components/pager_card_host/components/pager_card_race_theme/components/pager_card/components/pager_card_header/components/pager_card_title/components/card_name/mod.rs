mod model;
mod view;

pub use view::CardNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CardName(props: CardNameView) -> Element {
    let model = CardNameModel::from(&props);
    let name = model.name;
    rsx! {
        span {
            class: CLASS,
            {name}
        }
    }
}

assert_component!(CardName);
