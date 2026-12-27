pub mod components;
mod model;
mod view;

pub use view::ToastCardView;
mod style;

use components::toast_close_host::ToastCloseHost;
use components::toast_content::ToastContent;
use components::toast_icon::ToastIcon;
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
            ToastIcon {
                icon,
            }
            ToastContent {
                title,
                description,
            }
            ToastCloseHost {
                id,
                on_remove,
            }
        }
    }
}

assert_component!(ToastCard);
