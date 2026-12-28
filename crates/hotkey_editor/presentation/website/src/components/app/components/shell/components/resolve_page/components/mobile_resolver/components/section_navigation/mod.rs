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
pub fn SectionNavigation(props: SectionNavigationView) -> Element {
    let model = SectionNavigationModel::from(&props);
    let breadcrumbs = model.breadcrumbs;
    rsx! {
        nav {
            class: CLASS,
            aria_label: "Move categories",
            for breadcrumb in breadcrumbs {
                ResolveSectionTab {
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

assert_component!(SectionNavigation);
