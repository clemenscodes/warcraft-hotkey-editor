mod model;
mod view;

pub use view::StatusIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatusIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatusIcon(props: StatusIconView) -> Element {
    let model = StatusIconModel::from(&props);
    let icon = model.icon;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: icon,
        }
    }
}

assert_component!(StatusIcon);
