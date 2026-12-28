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
pub fn SourceLink(props: SourceLinkView) -> Element {
    let model = SourceLinkModel::from(&props);
    let label = model.label;
    let address = model.address;
    let icon = model.icon;
    rsx! {
        a {
            class: CLASS,
            href: address,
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
