pub mod components;
mod model;
mod view;

pub use view::CollisionKindNavigationView;
mod style;

use components::collision_kind_tab::CollisionKindTab;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionKindNavigationModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionKindNavigation(props: CollisionKindNavigationView) -> Element {
    let model = CollisionKindNavigationModel::from(&props);
    let breadcrumbs = model.breadcrumbs;
    rsx! {
        nav {
            class: CLASS,
            aria_label: "Collision kinds",
            for breadcrumb in breadcrumbs {
                CollisionKindTab {
                    key: "{breadcrumb.label}",
                    label: breadcrumb.label,
                    count: breadcrumb.count,
                    activity: breadcrumb.activity,
                    click_handler: breadcrumb.click_handler,
                }
            }
        }
    }
}

assert_component!(CollisionKindNavigation);
