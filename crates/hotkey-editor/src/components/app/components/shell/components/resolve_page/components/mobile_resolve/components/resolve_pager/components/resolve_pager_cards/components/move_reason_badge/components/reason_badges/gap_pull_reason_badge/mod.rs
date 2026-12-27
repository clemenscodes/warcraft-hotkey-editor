mod model;
mod view;

pub use view::GapPullReasonBadgeView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_pager::components::resolve_pager_cards::components::move_reason_badge::components::reason_badges::reason_badge::ReasonBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GapPullReasonBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GapPullReasonBadge(props: GapPullReasonBadgeModel) -> Element {
    let label = props.label;
    rsx! {
        span {
            class: CLASS,
            ReasonBadge {
                label,
            }
        }
    }
}

assert_component!(GapPullReasonBadge);
