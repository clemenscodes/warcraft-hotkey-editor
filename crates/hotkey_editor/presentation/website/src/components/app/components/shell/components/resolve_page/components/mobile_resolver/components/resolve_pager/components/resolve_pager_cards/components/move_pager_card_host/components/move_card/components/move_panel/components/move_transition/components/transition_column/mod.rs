mod model;
mod view;

pub use view::TransitionColumnView;
mod style;

use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TransitionColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TransitionColumn(props: TransitionColumnView) -> Element {
    let model = TransitionColumnModel::from(&props);
    let tooltip_positions = model.tooltip_positions;
    rsx! {
        div {
            class: CLASS,
            MiniGrid {
                tooltip_positions,
            }
        }
    }
}

assert_component!(TransitionColumn);
