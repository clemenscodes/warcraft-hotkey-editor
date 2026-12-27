pub mod components;
mod model;
mod view;

pub use view::BreadcrumbsView;
mod style;

pub use components::breadcrumb::BreadcrumbView;

use components::breadcrumb::Breadcrumb;
use components::trail_separator::TrailSeparator;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BreadcrumbsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Breadcrumbs(props: BreadcrumbsModel) -> Element {
    let breadcrumbs = props.breadcrumbs;
    let aria_label = props.aria_label;
    rsx! {
        nav { class: CLASS, aria_label,
            for (index , breadcrumb) in breadcrumbs.into_iter().enumerate() {
                if index > 0 {
                    TrailSeparator {}
                }
                Breadcrumb {
                    label: breadcrumb.label,
                    count: breadcrumb.count,
                    active: breadcrumb.active,
                    onclick: breadcrumb.onclick,
                }
            }
        }
    }
}

assert_component!(Breadcrumbs);
