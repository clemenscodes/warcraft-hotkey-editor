mod model;
mod view;

pub use view::HotkeyAltPositionPickerGridAnchorView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::command_grid_editor::CommandGridEditor;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyAltPositionPickerGridAnchorModel;

#[component]
pub fn HotkeyAltPositionPickerGridAnchor(props: HotkeyAltPositionPickerGridAnchorModel) -> Element {
    let grid_config = GridEditorView::from(&props);
    rsx! {
        div {
            class: CLASS,
            CommandGridEditor {
                ..grid_config,
            }
        }
    }
}

assert_component!(HotkeyAltPositionPickerGridAnchor);
