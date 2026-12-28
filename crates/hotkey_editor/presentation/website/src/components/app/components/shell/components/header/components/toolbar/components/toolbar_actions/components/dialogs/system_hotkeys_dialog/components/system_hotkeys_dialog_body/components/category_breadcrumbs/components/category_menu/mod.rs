pub mod components;
mod model;
pub mod presentation;
mod view;

pub use view::CategoryMenuView;

use components::closed_breadcrumbs_menu::ClosedBreadcrumbsMenu;
use components::open_breadcrumbs_menu::OpenBreadcrumbsMenu;
use dioxus::prelude::{Element, component, rsx};
use model::CategoryMenuModel;
use presentation::use_category_menu;
use tw_macro::assert_component;

#[component]
pub fn CategoryMenu(props: CategoryMenuView) -> Element {
    let model = CategoryMenuModel::from(&props);
    let tabs = use_category_menu(&model);
    if model.open_state {
        rsx! {
            OpenBreadcrumbsMenu {
                tabs,
            }
        }
    } else {
        rsx! {
            ClosedBreadcrumbsMenu {
                tabs,
            }
        }
    }
}

assert_component!(CategoryMenu);
