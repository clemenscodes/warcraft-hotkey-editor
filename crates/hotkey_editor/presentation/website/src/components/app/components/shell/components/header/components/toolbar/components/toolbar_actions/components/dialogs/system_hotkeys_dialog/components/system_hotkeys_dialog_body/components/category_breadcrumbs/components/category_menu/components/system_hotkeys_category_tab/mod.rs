pub mod components;
mod model;
mod presentation;
mod view;

pub use view::SystemHotkeysCategoryTabView;

use components::active_category_tab::ActiveCategoryTab;
use components::inactive_category_tab::InactiveCategoryTab;
use components::popover_active_category_tab::PopoverActiveCategoryTab;
use components::resting_category_tab::RestingCategoryTab;
use components::system_hotkeys_category_separator::SystemHotkeysCategorySeparator;
use dioxus::prelude::{Element, component, rsx};
use model::SystemHotkeysCategoryTabModel;
use presentation::use_system_hotkeys_category_tab;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysCategoryTab(props: SystemHotkeysCategoryTabView) -> Element {
    let model = SystemHotkeysCategoryTabModel::from(&props);
    let model = use_system_hotkeys_category_tab(&model);
    let menu_state = model.menu_state;
    let activity = model.activity;
    let separator_presence = model.separator_presence && !menu_state;
    let click_handler = model.click_handler;
    rsx! {
        if menu_state {
            if activity {
                PopoverActiveCategoryTab {
                    label: model.label.clone(),
                    click_handler,
                }
            } else {
                RestingCategoryTab {
                    label: model.label.clone(),
                    click_handler,
                }
            }
        } else if activity {
            ActiveCategoryTab {
                label: model.label.clone(),
                click_handler,
            }
        } else {
            InactiveCategoryTab {
                label: model.label.clone(),
                click_handler,
            }
        }
        if separator_presence {
            SystemHotkeysCategorySeparator {}
        }
    }
}

assert_component!(SystemHotkeysCategoryTab);
