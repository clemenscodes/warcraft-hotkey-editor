pub mod components;
mod model;
mod view;

pub use view::MobileResolveView;
mod style;

use components::adoption_bar::AdoptionBar;
use components::resolve_pager::ResolvePager;
use components::section_navigation::SectionNavigation;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MobileResolveModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MobileResolver(props: MobileResolveView) -> Element {
    let model = MobileResolveModel::from(&props);
    let moves_text = model.moves_text;
    let unresolved_count = model.unresolved_count;
    let adoption_state = model.adoption_state;
    let adoption_handler = model.adoption_handler;
    let breadcrumbs = model.breadcrumbs;
    let section = model.section;
    let obstacles = model.obstacles;
    rsx! {
        div {
            class: CLASS,
            AdoptionBar {
                moves_text,
                unresolved_count,
                adoption_state,
                adoption_handler,
            }
            SectionNavigation {
                breadcrumbs,
            }
            ResolvePager {
                section,
                obstacles,
            }
        }
    }
}

assert_component!(MobileResolver);
