mod model;
mod view;

pub use view::GridHeadingView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GridHeadingModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridHeading(props: GridHeadingView) -> Element {
    let model = GridHeadingModel::from(&props);
    let heading = model.heading;
    rsx! {
        h3 {
            class: CLASS,
            {heading}
        }
    }
}

assert_component!(GridHeading);
