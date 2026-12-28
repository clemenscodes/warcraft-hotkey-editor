pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::CollisionsButtonView;

use components::collisions_button_badge::CollisionsButtonBadge;
use crate::components::app::components::shell::components::header::components::toolbar::components::surface_button::SurfaceButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionsButtonModel;
use presentation::CollisionsButtonPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionsButton(props: CollisionsButtonView) -> Element {
    let model = CollisionsButtonModel::from(&props);
    let CollisionsButtonPresentation {
        surface_state,
        collision_count,
        count_label,
        accessible_label,
        icon,
        click_handler,
    } = CollisionsButtonPresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            "aria-label": accessible_label,
            SurfaceButton {
                icon,
                accessible_label: "View collisions",
                state: surface_state,
                click_handler,
            }
            if collision_count > 0 {
                CollisionsButtonBadge {
                    label: count_label,
                }
            }
        }
    }
}

assert_component!(CollisionsButton);
