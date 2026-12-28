pub mod components;
mod style;
mod view;

pub use view::EditorWorkspaceView;

use components::race_theme::RaceTheme;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EditorWorkspace() -> Element {
    let class = CLASS;
    rsx! {
        div {
            class,
            RaceTheme {}
        }
    }
}

assert_component!(EditorWorkspace);
