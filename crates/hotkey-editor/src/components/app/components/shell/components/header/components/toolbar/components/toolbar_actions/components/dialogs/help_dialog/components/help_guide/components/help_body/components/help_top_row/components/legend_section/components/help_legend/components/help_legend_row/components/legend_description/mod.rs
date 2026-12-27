mod model;
mod view;

pub use view::LegendDescriptionView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LegendDescriptionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LegendDescription(props: LegendDescriptionModel) -> Element {
    let description = props.description.clone();
    rsx! {
        span {
            class: CLASS,
            " {description}"
        }
    }
}

assert_component!(LegendDescription);
