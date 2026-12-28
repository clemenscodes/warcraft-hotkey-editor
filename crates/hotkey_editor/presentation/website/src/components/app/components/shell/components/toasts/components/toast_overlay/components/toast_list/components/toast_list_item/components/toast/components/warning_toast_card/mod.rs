mod data;
mod model;
mod presentation;
mod view;

pub use view::WarningToastCardView;
mod style;

use crate::components::app::components::shell::components::toasts::components::toast_overlay::components::toast_list::components::toast_list_item::components::toast::components::toast_card::ToastCard;
use data::ICON;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::WarningToastCardModel;
use presentation::WarningToastCardPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WarningToastCard(props: WarningToastCardView) -> Element {
    let model = WarningToastCardModel::from(&props);
    let WarningToastCardPresentation {
        title,
        description,
        identity,
    } = WarningToastCardPresentation::from(&model);
    let remove_handler = model.remove_handler;
    rsx! {
        div {
            class: CLASS,
            ToastCard {
                icon: ICON,
                title,
                description,
                identity,
                remove_handler,
            }
        }
    }
}

assert_component!(WarningToastCard);
