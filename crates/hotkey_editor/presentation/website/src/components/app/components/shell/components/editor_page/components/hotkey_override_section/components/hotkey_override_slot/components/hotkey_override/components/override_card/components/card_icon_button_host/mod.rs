pub mod components;
mod model;
mod view;

pub use view::CardIconButtonHostView;
mod style;

use components::card_icon_button::CardIconButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardIconButtonHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CardIconButtonHost(props: CardIconButtonHostView) -> Element {
    let model = CardIconButtonHostModel::from(&props);
    let icon = model.icon;
    let title = model.title;
    let accessible_label = model.accessible_label;
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            CardIconButton {
                icon,
                title,
                accessible_label,
                click_handler,
            }
        }
    }
}

assert_component!(CardIconButtonHost);
