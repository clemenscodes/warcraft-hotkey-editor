pub mod components;
mod model;
mod view;

pub use view::AdoptionBarView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::adoption_bar::components::adoption_button::AdoptionButton;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::adoption_bar::components::plan_summary::PlanSummary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AdoptionBarModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AdoptionBar(props: AdoptionBarView) -> Element {
    let model = AdoptionBarModel::from(&props);
    let moves_text = model.moves_text;
    let unresolved_count = model.unresolved_count;
    let adoption_state = model.adoption_state;
    let adoption_handler = model.adoption_handler;
    rsx! {
        header {
            class: CLASS,
            PlanSummary {
                moves_text,
                unresolved_count,
            }
            AdoptionButton {
                adoption_state,
                click_handler: adoption_handler,
            }
        }
    }
}

assert_component!(AdoptionBar);
