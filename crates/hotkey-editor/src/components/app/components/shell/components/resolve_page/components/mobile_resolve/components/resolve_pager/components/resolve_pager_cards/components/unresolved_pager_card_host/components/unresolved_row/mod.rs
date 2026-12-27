pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::UnresolvedRowView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_pager::components::resolve_pager_cards::components::move_reason_badge::MoveReasonBadge;
use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use components::fight_row::FightRow;
use components::move_transition::MoveTransition;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnresolvedRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnresolvedRow(props: UnresolvedRowModel) -> Element {
    let unresolved_view = props.unresolved_view;
    let tooltip_positions = presentation::tooltip_positions(&unresolved_view);
    rsx! {
        div {
            class: CLASS,
            MoveReasonBadge {
                kind: ReasonKind::Stuck,
                label: data::STUCK_LABEL,
            }
            FightRow {
                unresolved_view,
            }
            MoveTransition {
                tooltip_positions,
            }
        }
    }
}

assert_component!(UnresolvedRow);
