pub mod components;
mod model;
mod view;

pub use view::ToastOverlayView;
mod style;

use components::toast_list::ToastList;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastOverlayModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastOverlay(props: ToastOverlayView) -> Element {
    let model = ToastOverlayModel::from(&props);
    let toasts = model.toasts;
    let remove_handler = model.remove_handler;
    rsx! {
        div {
            class: CLASS,
            role: "region",
            "aria-label": "notifications",
            tabindex: "-1",
            ToastList {
                toasts,
                remove_handler,
            }
        }
    }
}

assert_component!(ToastOverlay);
