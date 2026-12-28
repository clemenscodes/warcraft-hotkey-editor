pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::UnresolvedRowView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::cause_badge::CauseBadge;
use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use components::fight_row::FightRow;
use components::move_transition::MoveTransition;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnresolvedRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnresolvedRow(props: UnresolvedRowView) -> Element {
    let model = UnresolvedRowModel::from(&props);
    let unresolved_view = model.unresolved_view;
    let tooltip_positions = presentation::compose_tooltip_positions(&unresolved_view);
    rsx! {
        div {
            class: CLASS,
            CauseBadge {
                kind: ReasonKind::StuckState,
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
