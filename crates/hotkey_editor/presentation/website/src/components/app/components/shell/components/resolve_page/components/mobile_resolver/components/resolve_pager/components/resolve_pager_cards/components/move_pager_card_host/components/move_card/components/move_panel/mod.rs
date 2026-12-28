pub mod components;
mod model;
mod presentation;
mod view;

pub use view::MovePanelView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::cause_badge::CauseBadge;
use components::fight_row::FightRow;
use components::move_transition::MoveTransition;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::MovePanelPresentation;
use model::MovePanelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MovePanel(props: MovePanelView) -> Element {
    let model = MovePanelModel::from(&props);
    let move_view = model.move_view;
    let model = MovePanelPresentation::from(&move_view);
    let MovePanelPresentation {
        reason_kind,
        reason_label,
        origin_positions,
        target_positions,
    } = model;
    rsx! {
        div {
            class: CLASS,
            CauseBadge {
                kind: reason_kind,
                label: reason_label,
            }
            FightRow {
                move_view,
            }
            MoveTransition {
                origin_positions,
                target_positions,
            }
        }
    }
}

assert_component!(MovePanel);
