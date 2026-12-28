pub mod components;
mod model;
mod presentation;
mod view;

pub use view::IslandDetailBodyView;

use crate::services::collision_selection::context::use_collision_selection;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::empty_detail::EmptyDetail;
use components::filled_island_detail::FilledIslandDetail;
use dioxus::prelude::{Element, component, rsx};
use model::IslandDetailBodyModel;
use tw_macro::assert_component;

#[component]
pub fn IslandDetailBody(props: IslandDetailBodyView) -> Element {
    let model = IslandDetailBodyModel::from(&props);
    let selected_island = use_collision_selection().selected_island();
    if let Some(island) = presentation::resolve_selection(&model, selected_island) {
        rsx! {
            FilledIslandDetail {
                island,
            }
        }
    } else {
        rsx! {
            EmptyDetail {
                prompt: presentation::EMPTY_PROMPT,
            }
        }
    }
}

assert_component!(IslandDetailBody);
