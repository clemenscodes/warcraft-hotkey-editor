mod data;
mod model;
mod presentation;
mod view;

pub use view::SuccessToastCardView;
mod style;

use crate::components::app::components::shell::components::toasts::components::toast_overlay::components::toast_list::components::toast_list_item::components::toast::components::toast_card::ToastCard;
use data::ICON;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SuccessToastCardModel;
use presentation::SuccessToastCardPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SuccessToastCard(props: SuccessToastCardView) -> Element {
    let model = SuccessToastCardModel::from(&props);
    let SuccessToastCardPresentation {
        title,
        description,
        identity,
    } = SuccessToastCardPresentation::from(&model);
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

assert_component!(SuccessToastCard);
