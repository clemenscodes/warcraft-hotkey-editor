mod model;
mod view;

pub use view::BreadcrumbCountView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BreadcrumbCountModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn BreadcrumbCount(props: BreadcrumbCountModel) -> Element {
    let count = props.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(BreadcrumbCount);
