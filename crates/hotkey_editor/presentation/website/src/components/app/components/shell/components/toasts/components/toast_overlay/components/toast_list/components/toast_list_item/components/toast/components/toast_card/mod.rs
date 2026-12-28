pub mod components;
mod model;
mod view;

pub use view::ToastCardView;
mod style;

use components::close_button_host::CloseButtonHost;
use components::status_icon::StatusIcon;
use components::toast_content::ToastContent;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastCardModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastCard(props: ToastCardView) -> Element {
    let model = ToastCardModel::from(&props);
    let icon = model.icon;
    let title = model.title;
    let description = model.description;
    let identity = model.identity;
    let remove_handler = model.remove_handler;
    rsx! {
        div {
            class: CLASS,
            role: "alertdialog",
            "aria-modal": "false",
            tabindex: "0",
            StatusIcon {
                icon,
            }
            ToastContent {
                title,
                description,
            }
            CloseButtonHost {
                identity,
                remove_handler,
            }
        }
    }
}

assert_component!(ToastCard);
