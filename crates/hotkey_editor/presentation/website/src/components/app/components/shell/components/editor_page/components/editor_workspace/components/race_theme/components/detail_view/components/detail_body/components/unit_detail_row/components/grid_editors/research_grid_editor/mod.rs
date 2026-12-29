use super::grid_editor::{GridEditor, GridEditorView};
use dioxus::prelude::{Element, component, rsx};
use hotkey_editor_application::grid::GridBehavior;
use tw_macro::assert_component;

#[component]
pub fn ResearchGridEditor(props: GridEditorView) -> Element {
    rsx! {
        GridEditor {
            behavior: GridBehavior::ResearchMenu,
            ..props
        }
    }
}

assert_component!(ResearchGridEditor);
