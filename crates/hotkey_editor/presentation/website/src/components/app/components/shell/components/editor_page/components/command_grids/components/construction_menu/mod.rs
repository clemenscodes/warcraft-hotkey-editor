mod model;
mod view;

pub use view::ConstructionMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::command_grid_editor::CommandGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::ConstructionMenuModel;

#[component]
pub fn ConstructionMenu(props: ConstructionMenuView) -> Element {
    let model = ConstructionMenuModel::from(&props);
    let Some(configuration) = model.configuration else {
        return rsx! {};
    };
    rsx! {
        CommandGridEditor {
            ..configuration,
        }
    }
}

assert_component!(ConstructionMenu);
