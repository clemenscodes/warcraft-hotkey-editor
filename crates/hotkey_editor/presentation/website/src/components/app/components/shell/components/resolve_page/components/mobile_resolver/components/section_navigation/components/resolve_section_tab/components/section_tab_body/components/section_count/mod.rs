mod model;
mod view;

pub use view::SectionCountView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionCountModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionCount(props: SectionCountView) -> Element {
    let model = SectionCountModel::from(&props);
    let count = model.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(SectionCount);
