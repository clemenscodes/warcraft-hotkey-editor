mod model;
mod view;

pub use view::FooterLinkIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FooterLinkIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FooterLinkIcon(props: FooterLinkIconView) -> Element {
    let model = FooterLinkIconModel::from(&props);
    let Some(graphic) = model.icon else {
        return rsx! {};
    };
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: graphic,
        }
    }
}

assert_component!(FooterLinkIcon);
