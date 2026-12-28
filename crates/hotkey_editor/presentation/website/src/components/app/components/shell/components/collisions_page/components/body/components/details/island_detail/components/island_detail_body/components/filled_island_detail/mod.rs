pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FilledIslandDetailView;
mod style;

use components::group_detail_header::GroupDetailHeader;
use components::island_conflict_grid::IslandConflictGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FilledIslandDetailModel;
use presentation::FilledIslandDetailPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilledIslandDetail(props: FilledIslandDetailView) -> Element {
    let model = FilledIslandDetailModel::from(&props);
    let FilledIslandDetailPresentation {
        coordinate,
        count,
        conflicts,
    } = FilledIslandDetailPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            GroupDetailHeader {
                coordinate,
                count,
            }
            IslandConflictGrid {
                conflicts,
            }
        }
    }
}

assert_component!(FilledIslandDetail);
