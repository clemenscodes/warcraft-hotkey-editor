mod model;
mod view;

pub use view::ActiveBreadcrumbView;
mod style;

use super::breadcrumb_count::BreadcrumbCount;
use super::breadcrumb_label::BreadcrumbLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveBreadcrumbModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveBreadcrumb(props: ActiveBreadcrumbModel) -> Element {
    let text = props.label;
    let count = props.count;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-current": "page",
            onclick,
            BreadcrumbLabel {
                text,
            }
            BreadcrumbCount {
                count,
            }
        }
    }
}

assert_component!(ActiveBreadcrumb);
