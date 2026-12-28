mod model;
mod view;

pub use view::FightReasonBadgeView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::cause_badge::components::reason_badges::reason_badge::ReasonBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightReasonBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightReasonBadge(props: FightReasonBadgeView) -> Element {
    let model = FightReasonBadgeModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            ReasonBadge {
                label,
            }
        }
    }
}

assert_component!(FightReasonBadge);
