pub mod components;
mod model;
mod view;

pub use view::CollisionCardLeadingView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use components::hotkey_unit_row_icon_host::HotkeyUnitRowIconHost;
use components::island_row_mini_grid_slot::IslandRowMiniGridSlot;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::CollisionCardLeadingModel;

#[component]
pub fn CollisionCardLeading(props: CollisionCardLeadingModel) -> Element {
    match props.content {
        CollisionCardContent::Unit { icon_url, name, .. } => {
            rsx! {
                HotkeyUnitRowIconHost {
                    icon_url,
                    alt: name,
                }
            }
        }
        CollisionCardContent::Island { coordinate } => {
            rsx! {
                IslandRowMiniGridSlot {
                    coordinate,
                }
            }
        }
    }
}

assert_component!(CollisionCardLeading);
