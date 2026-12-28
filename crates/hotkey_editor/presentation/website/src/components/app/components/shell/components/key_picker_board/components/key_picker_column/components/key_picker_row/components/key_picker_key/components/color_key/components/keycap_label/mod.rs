mod model;
mod presentation;
mod view;

pub use view::KeycapLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::KeycapLabelModel;
use presentation::KeycapGlyph;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn KeycapLabel(props: KeycapLabelView) -> Element {
    let model = KeycapLabelModel::from(&props);
    let label = model.label;
    let glyph = KeycapGlyph::from(label.as_str());
    match glyph {
        KeycapGlyph::Icon { icon, name } => rsx! {
            span {
                class: CLASS,
                role: "img",
                aria_label: name,
                dangerous_inner_html: icon,
            }
        },
        KeycapGlyph::Text => rsx! {
            span {
                class: CLASS,
                {label}
            }
        },
    }
}

assert_component!(KeycapLabel);
