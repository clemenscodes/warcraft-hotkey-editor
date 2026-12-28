mod model;
mod view;

pub use view::FooterHeartView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FooterHeartModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FooterHeart(props: FooterHeartView) -> Element {
    let model = FooterHeartModel::from(&props);
    let graphic = model.graphic;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: graphic,
        }
    }
}

assert_component!(FooterHeart);
