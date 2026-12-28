pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitDetailRowView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::HotkeyOverrideSection;
use crate::components::app::components::shell::components::editor_page::components::command_grids::CommandGrids;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailRowModel;
use presentation::UnitDetailRowPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailRow(props: UnitDetailRowView) -> Element {
    let model = UnitDetailRowModel::from(&props);
    let UnitDetailRowPresentation {
        unit_identity,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        override_target,
    } = UnitDetailRowPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            CommandGrids {
                unit_identity,
                command_card_slots,
                build_menu_slots,
                uprooted_menu_slots,
                research_menu_slots,
            }
            HotkeyOverrideSection {
                override_target,
            }
        }
    }
}

assert_component!(UnitDetailRow);
