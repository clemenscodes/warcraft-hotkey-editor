use super::grid_editor::{GridEditor, GridEditorView};
use dioxus::prelude::{Element, component, rsx};
use hotkey_editor_application::grid::GridBehavior;
use tw_macro::assert_component;

#[component]
pub fn CommandGridEditor(props: GridEditorView) -> Element {
    rsx! {
        GridEditor {
            behavior: GridBehavior::CommandCard,
            ..props
        }
    }
}

assert_component!(CommandGridEditor);
