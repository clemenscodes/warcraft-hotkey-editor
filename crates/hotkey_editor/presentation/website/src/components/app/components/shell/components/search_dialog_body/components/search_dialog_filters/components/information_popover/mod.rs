pub mod components;
mod model;
mod presentation;
mod view;

pub use view::InformationPopoverView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::popover_backdrop::PopoverBackdrop;
use components::information_popover_bubble::InformationPopoverBubble;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InformationPopoverModel;
use presentation::{InformationPopoverPresentation, use_information_popover};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InformationPopover(props: InformationPopoverView) -> Element {
    let model = InformationPopoverModel::from(&props);
    let InformationPopoverPresentation {
        text,
        open_state,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    } = use_information_popover(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Explain",
            aria_expanded: open_state,
            onclick: move |event| toggle.call(event),
            "?"
            if mount_state {
                InformationPopoverBubble {
                    text,
                    departure_state: departure_state,
                }
            }
            if open_state {
                PopoverBackdrop {
                    click_handler: dismiss,
                }
            }
        }
    }
}

assert_component!(InformationPopover);
