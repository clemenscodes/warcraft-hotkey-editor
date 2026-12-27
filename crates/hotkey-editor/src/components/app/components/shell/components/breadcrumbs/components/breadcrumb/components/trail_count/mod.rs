mod model;
mod view;

pub use view::TrailCountView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TrailCountModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn TrailCount(props: TrailCountModel) -> Element {
    let count = props.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(TrailCount);
