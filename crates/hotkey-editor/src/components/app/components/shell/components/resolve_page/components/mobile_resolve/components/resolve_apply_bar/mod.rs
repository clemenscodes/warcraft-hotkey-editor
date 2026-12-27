pub mod components;
mod model;
mod view;

pub use view::ResolveApplyBarView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_apply_bar::components::apply_button::ApplyButton;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolve::components::resolve_apply_bar::components::plan_summary::PlanSummary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolveApplyBarModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolveApplyBar(props: ResolveApplyBarModel) -> Element {
    let moves_text = props.moves_text;
    let unresolved_count = props.unresolved_count;
    let run_state = props.run_state;
    let on_apply = props.on_apply;
    rsx! {
        header {
            class: CLASS,
            PlanSummary {
                moves_text,
                unresolved_count,
            }
            ApplyButton {
                run_state,
                onclick: on_apply,
            }
        }
    }
}

assert_component!(ResolveApplyBar);
