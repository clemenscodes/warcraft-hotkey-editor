pub mod components;
mod presentation;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::popover_backdrop::PopoverBackdrop;
use components::race_scope_panel::RaceScopePanel;
use components::scope_trigger::ScopeTrigger;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{RaceScopeMenuPresentation, use_race_scope_menu};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceScopeMenu() -> Element {
    let RaceScopeMenuPresentation {
        summary,
        open_state,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    } = use_race_scope_menu();
    rsx! {
        div {
            class: CLASS,
            ScopeTrigger {
                summary,
                open_state,
                click_handler: toggle,
            }
            if mount_state {
                RaceScopePanel {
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

assert_component!(RaceScopeMenu);
