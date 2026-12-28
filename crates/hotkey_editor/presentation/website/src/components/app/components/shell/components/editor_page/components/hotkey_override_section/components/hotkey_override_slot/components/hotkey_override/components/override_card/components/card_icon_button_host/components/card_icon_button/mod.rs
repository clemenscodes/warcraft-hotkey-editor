mod model;
mod view;

pub use view::CardIconButtonView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::CardIconButtonModel;

#[component]
pub fn CardIconButton(props: CardIconButtonView) -> Element {
    let model = CardIconButtonModel::from(&props);
    let icon = model.icon;
    let title = model.title;
    let accessible_label = model.accessible_label;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            title,
            aria_label: accessible_label,
            onclick: move |_| click_handler.call(()),
            dangerous_inner_html: icon,
        }
    }
}

assert_component!(CardIconButton);
