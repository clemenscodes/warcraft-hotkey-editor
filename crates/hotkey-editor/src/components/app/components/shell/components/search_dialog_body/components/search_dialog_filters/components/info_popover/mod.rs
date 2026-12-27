pub mod components;
mod model;
mod presentation;
mod view;

pub use view::InfoPopoverView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::popover_backdrop::PopoverBackdrop;
use components::info_popover_bubble::InfoPopoverBubble;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoPopoverModel;
use presentation::{InfoPopoverPresentation, use_info_popover};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoPopover(props: InfoPopoverModel) -> Element {
    let InfoPopoverPresentation {
        text,
        is_open,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    } = use_info_popover(&props);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Explain",
            aria_expanded: is_open,
            onclick: move |event| toggle.call(event),
            "?"
            if mount_state {
                InfoPopoverBubble {
                    text,
                    departure_state: departure_state,
                }
            }
            if is_open {
                PopoverBackdrop {
                    onclick: dismiss,
                }
            }
        }
    }
}

assert_component!(InfoPopover);
