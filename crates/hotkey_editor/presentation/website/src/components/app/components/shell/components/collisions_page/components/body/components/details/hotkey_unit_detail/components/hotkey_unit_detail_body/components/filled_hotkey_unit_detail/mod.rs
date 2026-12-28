pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FilledHotkeyUnitDetailView;
mod style;

use components::hotkey_conflict_grid::HotkeyConflictGrid;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::header_block::HeaderBlock;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FilledHotkeyUnitDetailModel;
use presentation::FilledHotkeyUnitDetailPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilledHotkeyUnitDetail(props: FilledHotkeyUnitDetailView) -> Element {
    let model = FilledHotkeyUnitDetailModel::from(&props);
    let FilledHotkeyUnitDetailPresentation {
        unit,
        count,
        unit_identity,
        conflicts,
    } = FilledHotkeyUnitDetailPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            HeaderBlock {
                unit,
                count,
            }
            HotkeyConflictGrid {
                conflicts,
                unit_identity,
            }
        }
    }
}

assert_component!(FilledHotkeyUnitDetail);
