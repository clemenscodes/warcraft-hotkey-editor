mod model;
mod view;

pub use view::HelpInlineIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpInlineIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpInlineIcon(props: HelpInlineIconView) -> Element {
    let model = HelpInlineIconModel::from(&props);
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: model.icon,
        }
    }
}

assert_component!(HelpInlineIcon);
