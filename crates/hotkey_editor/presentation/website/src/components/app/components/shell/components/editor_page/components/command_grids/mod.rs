pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::CommandGridsView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::command_grid_editor::CommandGridEditor;
use components::construction_menu::ConstructionMenu;
use components::research_menu::ResearchMenu;
use components::uprooted_menu::UprootedMenu;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CommandGridsModel;
use presentation::use_command_grids;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CommandGrids(props: CommandGridsView) -> Element {
    let model = CommandGridsModel::from(&props);
    let scroll_handler = model.scroll_handler;
    let model = use_command_grids(&model);
    let build_menu = model.build_menu;
    let uproot_state = model.uproot_state;
    let research = model.research;
    rsx! {
        div {
            class: CLASS,
            onscroll: move |event| {
                scroll_handler
                    .iter()
                    .for_each(|scroll_handler| scroll_handler.call(event.clone()));
            },
            CommandGridEditor {
                ..model.command_card,
            }
            ConstructionMenu {
                configuration: build_menu,
            }
            UprootedMenu {
                configuration: uproot_state,
            }
            ResearchMenu {
                configuration: research,
            }
        }
    }
}

assert_component!(CommandGrids);
