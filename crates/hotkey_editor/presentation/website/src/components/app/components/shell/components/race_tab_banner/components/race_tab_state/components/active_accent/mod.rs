mod model;
mod view;

pub use view::ActiveAccentView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveAccentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveAccent(props: ActiveAccentView) -> Element {
    let model = ActiveAccentModel::from(&props);
    let concealment = model.concealment;
    rsx! {
        div {
            class: CLASS,
            aria_hidden: concealment,
        }
    }
}

assert_component!(ActiveAccent);
