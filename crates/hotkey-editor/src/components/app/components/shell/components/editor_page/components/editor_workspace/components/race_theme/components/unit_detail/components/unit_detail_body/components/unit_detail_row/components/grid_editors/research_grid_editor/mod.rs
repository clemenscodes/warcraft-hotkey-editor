use super::grid_editor::{GridEditor, GridEditorView};
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use warcraft_keybinds::ResearchBehavior;

#[component]
pub fn ResearchGridEditor(props: GridEditorView) -> Element {
    rsx! {
        GridEditor::<ResearchBehavior> {
            config: props,
        }
    }
}

assert_component!(ResearchGridEditor);
