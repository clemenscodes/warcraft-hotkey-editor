mod model;
mod view;

pub use view::SectionCountView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionCountModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionCount(props: SectionCountModel) -> Element {
    let count = props.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(SectionCount);
