mod model;
mod view;

pub use view::HotkeyAlternativePositionPickerGridAnchorView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::command_grid_editor::CommandGridEditor;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyAlternativePositionPickerGridAnchorModel;

#[component]
pub fn HotkeyAlternativePositionPickerGridAnchor(
    props: HotkeyAlternativePositionPickerGridAnchorView,
) -> Element {
    let model = HotkeyAlternativePositionPickerGridAnchorModel::from(&props);
    let grid_configuration = GridEditorView::from(&model);
    rsx! {
        div {
            class: CLASS,
            CommandGridEditor {
                ..grid_configuration,
            }
        }
    }
}

assert_component!(HotkeyAlternativePositionPickerGridAnchor);
