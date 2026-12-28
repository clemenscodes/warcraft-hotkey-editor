mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MaximumHeadingModel;
use style::CLASS;
use tw_macro::assert_component;
use view::MaximumHeadingView;

#[component]
pub fn MaximumHeading(props: MaximumHeadingView) -> Element {
    let model = MaximumHeadingModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(MaximumHeading);
