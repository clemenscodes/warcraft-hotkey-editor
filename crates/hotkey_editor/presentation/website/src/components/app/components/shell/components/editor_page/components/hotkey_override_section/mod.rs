pub mod components;
mod data;
mod model;
mod view;

pub use view::HotkeyOverrideSectionView;
mod style;

use crate::components::app::components::shell::components::grid_heading::GridHeading;
use components::hotkey_override_slot::HotkeyOverrideSlot;
use data::HEADING;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyOverrideSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyOverrideSection(props: HotkeyOverrideSectionView) -> Element {
    let model = HotkeyOverrideSectionModel::from(&props);
    let override_target = model.override_target;
    let detail = override_target.maybe_detail().cloned();
    let active_container_slots = override_target.active_slots().clone();
    rsx! {
        aside {
            class: CLASS,
            GridHeading {
                heading: HEADING,
            }
            HotkeyOverrideSlot {
                detail,
                active_container_slots,
            }
        }
    }
}

assert_component!(HotkeyOverrideSection);
