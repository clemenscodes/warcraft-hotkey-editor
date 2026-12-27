mod model;
mod view;

pub use view::ResearchMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::research_grid_editor::ResearchGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::ResearchMenuModel;

#[component]
pub fn ResearchMenu(props: ResearchMenuModel) -> Element {
    let Some(config) = props.config else {
        return rsx! {};
    };
    rsx! {
        ResearchGridEditor {
            ..config,
        }
    }
}

assert_component!(ResearchMenu);
