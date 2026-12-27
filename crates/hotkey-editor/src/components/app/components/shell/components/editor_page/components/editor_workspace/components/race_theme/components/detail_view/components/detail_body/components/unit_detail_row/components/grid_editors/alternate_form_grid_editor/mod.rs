use super::grid_editor::{GridEditor, GridEditorView};
use dioxus::prelude::{Element, component, rsx};
use keybind_application::grid::GridBehavior;
use tw_macro::assert_component;

#[component]
pub fn AlternateFormGridEditor(props: GridEditorView) -> Element {
    rsx! {
        GridEditor {
            behavior: GridBehavior::AlternateForm,
            config: props,
        }
    }
}

assert_component!(AlternateFormGridEditor);
