mod model;
mod view;

pub use view::IdleBreadcrumbView;
mod style;

use super::breadcrumb_count::BreadcrumbCount;
use super::breadcrumb_label::BreadcrumbLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IdleBreadcrumbModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IdleBreadcrumb(props: IdleBreadcrumbModel) -> Element {
    let text = props.label;
    let count = props.count;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-current": "false",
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

assert_component!(IdleBreadcrumb);
