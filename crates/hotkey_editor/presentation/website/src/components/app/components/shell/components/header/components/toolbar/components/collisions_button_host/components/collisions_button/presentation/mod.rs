use super::model::CollisionsButtonModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::surface_button::SurfaceState;
use crate::components::app::components::shell::components::icons::{
    ICON_COLLISIONS, ICON_COLLISIONS_CLEAR,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub struct CollisionsButtonPresentation {
    pub(super) surface_state: SurfaceState,
    pub(super) collision_count: usize,
    pub(super) count_label: String,
    pub(super) accessible_label: String,
    pub(super) icon: &'static str,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl From<&CollisionsButtonModel> for CollisionsButtonPresentation {
    fn from(props: &CollisionsButtonModel) -> Self {
        let summary = props.summary;
        let click_handler = props.click_handler;
        let collision_count = summary.count_collisions();
        let has_collisions = collision_count > 0;
        let surface_state = if has_collisions {
            SurfaceState::Attention
        } else {
            SurfaceState::Clear
        };
        let count_label = if collision_count >= 100 {
            String::from("99+")
        } else {
            collision_count.to_string()
        };
        let accessible_label = if has_collisions {
            format!("Collisions \u{2014} {collision_count} to review")
        } else {
            String::from("Collisions \u{2014} your config is clean")
        };
        let icon = if has_collisions {
            ICON_COLLISIONS
        } else {
            ICON_COLLISIONS_CLEAR
        };
        Self {
            surface_state,
            collision_count,
            count_label,
            accessible_label,
            icon,
            click_handler,
        }
    }
}

impl Layer for CollisionsButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CollisionsButtonPresentation {
    type Model = CollisionsButtonModel;
}
