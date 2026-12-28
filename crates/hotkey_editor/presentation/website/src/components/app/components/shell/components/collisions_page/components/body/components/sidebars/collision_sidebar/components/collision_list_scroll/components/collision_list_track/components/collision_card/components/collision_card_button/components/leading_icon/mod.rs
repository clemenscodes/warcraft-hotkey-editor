pub mod components;
mod model;
mod view;

pub use view::LeadingIconView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use components::hotkey_unit_row_icon_host::HotkeyUnitRowIconHost;
use components::island_row_mini_grid_slot::IslandRowMiniGridSlot;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::LeadingIconModel;

#[component]
pub fn LeadingIcon(props: LeadingIconView) -> Element {
    let model = LeadingIconModel::from(&props);
    match model.content {
        CollisionCardContent::Unit {
            icon_address, name, ..
        } => {
            rsx! {
                HotkeyUnitRowIconHost {
                    icon_address,
                    alternative: name,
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

assert_component!(LeadingIcon);
