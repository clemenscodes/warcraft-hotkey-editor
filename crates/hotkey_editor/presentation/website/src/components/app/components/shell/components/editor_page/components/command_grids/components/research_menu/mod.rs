mod model;
mod view;

pub use view::ResearchMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::research_grid_editor::ResearchGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::ResearchMenuModel;

#[component]
pub fn ResearchMenu(props: ResearchMenuView) -> Element {
    let model = ResearchMenuModel::from(&props);
    let Some(configuration) = model.configuration else {
        return rsx! {};
    };
    rsx! {
        ResearchGridEditor {
            ..configuration,
        }
    }
}

assert_component!(ResearchMenu);
