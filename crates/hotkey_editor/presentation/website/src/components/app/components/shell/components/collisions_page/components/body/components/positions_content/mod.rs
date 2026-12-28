mod model;
mod view;

pub use view::PositionsContentView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::island_detail::IslandDetail;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::island_sidebar::IslandSidebar;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PositionsContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PositionsContent(props: PositionsContentView) -> Element {
    let model = PositionsContentModel::from(&props);
    let sidebar_islands = model.islands.clone();
    let detail_islands = model.islands;
    rsx! {
        div {
            class: CLASS,
            IslandSidebar {
                islands: sidebar_islands,
            }
            IslandDetail {
                islands: detail_islands,
            }
        }
    }
}

assert_component!(PositionsContent);
