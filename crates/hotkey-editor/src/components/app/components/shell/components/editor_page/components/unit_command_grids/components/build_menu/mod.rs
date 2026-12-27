mod model;
mod view;

pub use view::BuildMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::command_grid_editor::CommandGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::BuildMenuModel;

#[component]
pub fn BuildMenu(props: BuildMenuModel) -> Element {
    let Some(config) = props.config else {
        return rsx! {};
    };
    rsx! {
        CommandGridEditor {
            ..config,
        }
    }
}

assert_component!(BuildMenu);
