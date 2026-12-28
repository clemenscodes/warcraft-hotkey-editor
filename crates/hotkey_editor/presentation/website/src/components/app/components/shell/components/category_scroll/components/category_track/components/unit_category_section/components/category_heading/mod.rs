pub mod components;
mod model;
mod view;

pub use view::CategoryHeadingView;
mod style;

use components::category_chevron::CategoryChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CategoryHeadingModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CategoryHeading(props: CategoryHeadingView) -> Element {
    let model = CategoryHeadingModel::from(&props);
    let collapse_state = model.collapse_state;
    let label = model.label;
    let toggle_handler = model.toggle_handler;
    rsx! {
        button {
            class: CLASS,
            onclick: toggle_handler,
            CategoryChevron {
                collapse_state,
            }
            {label}
        }
    }
}

assert_component!(CategoryHeading);
