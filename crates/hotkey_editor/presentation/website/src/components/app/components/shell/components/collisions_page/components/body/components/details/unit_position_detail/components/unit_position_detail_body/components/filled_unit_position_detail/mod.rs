pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FilledUnitPositionDetailView;
mod style;

use components::unit_position_conflict_grid::UnitPositionConflictGrid;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::header_block::HeaderBlock;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FilledUnitPositionDetailModel;
use presentation::FilledUnitPositionDetailPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilledUnitPositionDetail(props: FilledUnitPositionDetailView) -> Element {
    let model = FilledUnitPositionDetailModel::from(&props);
    let FilledUnitPositionDetailPresentation {
        unit,
        count,
        unit_identity,
        conflicts,
    } = FilledUnitPositionDetailPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            HeaderBlock {
                unit,
                count,
            }
            UnitPositionConflictGrid {
                conflicts,
                unit_identity,
            }
        }
    }
}

assert_component!(FilledUnitPositionDetail);
