use super::grid_editor::{GridEditor, GridEditorView};
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use warcraft_keybinds::AlternateFormBehavior;

#[component]
pub fn AlternateFormGridEditor(props: GridEditorView) -> Element {
    rsx! {
        GridEditor::<AlternateFormBehavior> {
            config: props,
        }
    }
}

assert_component!(AlternateFormGridEditor);
