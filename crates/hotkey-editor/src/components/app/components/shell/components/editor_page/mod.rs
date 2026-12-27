pub mod components;
mod frame;
mod model;
mod presentation;
mod view;

pub use view::EditorPageView;
mod style;

use crate::services::viewport::use_is_pager_viewport;
use components::editor_tabs_bar::EditorTabsBarView;
use components::editor_workspace::EditorWorkspaceView;
use components::mobile_editor::MobileEditor;
use components::mobile_race_nav::MobileRaceNav;
use dioxus::prelude::{Element, GlobalAttributesExtension, component, rsx};
use frame::EditorPageFrame;
use frame_infrastructure_container_dioxus::page::Page;
use model::EditorPageModel;
use presentation::use_editor_page;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EditorPage(props: EditorPageModel) -> Element {
    use_editor_page(&props);
    let is_pager = use_is_pager_viewport();
    if is_pager {
        return rsx! {
            MobileRaceNav {}
            MobileEditor {}
        };
    }
    let header = EditorTabsBarView;
    let body = EditorWorkspaceView;
    let frame = EditorPageFrame { header, body };
    rsx! {
        Page {
            class: CLASS,
            frame,
        }
    }
}

assert_component!(EditorPage);
