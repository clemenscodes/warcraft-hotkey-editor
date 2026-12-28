mod model;
mod view;

pub use view::ButtonIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ButtonIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ButtonIcon(props: ButtonIconView) -> Element {
    let model = ButtonIconModel::from(&props);
    let icon = model.icon;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: icon,
        }
    }
}

assert_component!(ButtonIcon);
