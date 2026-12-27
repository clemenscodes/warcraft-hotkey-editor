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
pub fn ToastCard(props: ToastCardModel) -> Element {
    let icon = props.icon;
    let title = props.title;
    let description = props.description;
    let id = props.id;
    let on_remove = props.on_remove;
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
                id,
                on_remove,
            }
        }
    }
}

assert_component!(ToastCard);
