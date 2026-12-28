mod model;
mod view;

pub use view::HeadingLineView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HeadingLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeadingLine(props: HeadingLineView) -> Element {
    let model = HeadingLineModel::from(&props);
    let heading = model.heading;
    rsx! {
        h3 {
            class: CLASS,
            {heading}
        }
    }
}

assert_component!(HeadingLine);
