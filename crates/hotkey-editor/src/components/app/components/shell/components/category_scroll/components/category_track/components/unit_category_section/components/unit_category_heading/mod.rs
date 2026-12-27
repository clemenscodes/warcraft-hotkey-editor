pub mod components;
mod model;
mod view;

pub use view::UnitCategoryHeadingView;
mod style;

use components::category_chevron::CategoryChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitCategoryHeadingModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitCategoryHeading(props: UnitCategoryHeadingModel) -> Element {
    let collapse_state = props.collapse_state;
    let label = props.label;
    let on_toggle = props.on_toggle;
    rsx! {
        button {
            class: CLASS,
            onclick: on_toggle,
            CategoryChevron {
                collapse_state,
            }
            {label}
        }
    }
}

assert_component!(UnitCategoryHeading);
