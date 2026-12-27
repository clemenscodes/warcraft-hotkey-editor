mod model;
mod view;

pub use view::UprootedMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::alternate_form_grid_editor::AlternateFormGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::UprootedMenuModel;

#[component]
pub fn UprootedMenu(props: UprootedMenuModel) -> Element {
    let Some(config) = props.config else {
        return rsx! {};
    };
    rsx! {
        AlternateFormGridEditor {
            ..config,
        }
    }
}

assert_component!(UprootedMenu);
