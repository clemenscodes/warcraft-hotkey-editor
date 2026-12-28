mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RegenerationHeadingModel;
use style::CLASS;
use tw_macro::assert_component;
use view::RegenerationHeadingView;

#[component]
pub fn RegenerationHeading(props: RegenerationHeadingView) -> Element {
    let model = RegenerationHeadingModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(RegenerationHeading);
