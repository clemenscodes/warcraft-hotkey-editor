use crate::services::navigation::app_view::CollisionKind;
use super::model::IslandSidebarModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::{CollisionCardContent, CollisionCardData};
use crate::services::collision_selection::context::use_collision_selection;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt};
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct IslandSidebarPresentation {
    pub(super) cards: Vec<CollisionCardData>,
}

impl Layer for IslandSidebarPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for IslandSidebarPresentation {
    type Model = IslandSidebarModel;
}

pub(super) fn use_island_sidebar_presentation(
    props: &IslandSidebarModel,
) -> IslandSidebarPresentation {
    let selected_island = use_collision_selection().selected_island();
    let view_navigation = use_view_navigation();
    let selected_key = selected_island.read().clone();
    let cards = props
        .islands
        .iter()
        .map(|island| {
            let selection_state = selected_key.as_deref() == Some(island.key());
            let coordinate = island.coordinate();
            let collision_count = island.collision_count();
            let clicked_key = island.key().to_owned();
            let click_handler = EventHandler::new(move |_event: MouseEvent| {
                view_navigation
                    .select_collision_entry(CollisionKind::Positions, clicked_key.clone())
            });
            let content = CollisionCardContent::Island { coordinate };
            CollisionCardData {
                selection_state,
                click_handler,
                count: collision_count,
                content,
            }
        })
        .collect();
    IslandSidebarPresentation { cards }
}
