pub mod components;
mod model;
mod view;

pub use view::SectionNavigationView;
mod style;

use components::resolve_section_tab::ResolveSectionTab;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionNavigationModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionNavigation(props: SectionNavigationModel) -> Element {
    let breadcrumbs = props.breadcrumbs;
    rsx! {
        nav {
            class: CLASS,
            aria_label: "Move categories",
            for breadcrumb in breadcrumbs {
                ResolveSectionTab {
                    key: "{breadcrumb.label}",
                    label: breadcrumb.label,
                    count: breadcrumb.count,
                    active: breadcrumb.active,
                    onclick: breadcrumb.onclick,
                }
            }
        }
    }
}

assert_component!(SectionNavigation);
