mod model;
mod view;

pub use view::UprootedMenuView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::alternate_form_grid_editor::AlternateFormGridEditor;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::UprootedMenuModel;

#[component]
pub fn UprootedMenu(props: UprootedMenuView) -> Element {
    let model = UprootedMenuModel::from(&props);
    let Some(configuration) = model.configuration else {
        return rsx! {};
    };
    rsx! {
        AlternateFormGridEditor {
            ..configuration,
        }
    }
}

assert_component!(UprootedMenu);
