pub mod components;
mod model;
mod view;

pub use view::SourceLinkView;
mod style;

use components::footer_link_icon::FooterLinkIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SourceLinkModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SourceLink(props: SourceLinkModel) -> Element {
    let label = props.label;
    let href = props.href;
    let icon = props.icon;
    rsx! {
        a {
            class: CLASS,
            href,
            target: "_blank",
            rel: "noopener noreferrer",
            FooterLinkIcon {
                icon,
            }
            {label}
        }
    }
}

assert_component!(SourceLink);
