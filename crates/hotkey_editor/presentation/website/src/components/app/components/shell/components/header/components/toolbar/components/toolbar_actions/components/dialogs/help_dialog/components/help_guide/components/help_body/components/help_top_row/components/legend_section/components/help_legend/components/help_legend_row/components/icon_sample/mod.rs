mod model;
mod view;

pub use view::IconSampleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IconSampleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IconSample(props: IconSampleView) -> Element {
    let model = IconSampleModel::from(&props);
    let icon = model.icon;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: icon,
        }
    }
}

assert_component!(IconSample);
