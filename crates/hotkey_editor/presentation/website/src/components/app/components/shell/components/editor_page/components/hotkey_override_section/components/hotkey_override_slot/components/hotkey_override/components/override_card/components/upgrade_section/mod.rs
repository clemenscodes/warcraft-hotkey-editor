pub mod components;
mod model;
mod view;

pub use view::UpgradeSectionView;
mod style;

use components::upgrade_section_header::UpgradeSectionHeader;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UpgradeSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UpgradeSection(props: UpgradeSectionView) -> Element {
    let model = UpgradeSectionModel::from(&props);
    if !model.visibility {
        return rsx! {};
    }
    let UpgradeSectionModel {
        visibility: _,
        upgrade_hotkey_label,
        upgrade_edit_state,
        upgrade_token_specialty,
        position_click_handler,
        hotkey_activate_handler,
    } = model;
    rsx! {
        div {
            class: CLASS,
            UpgradeSectionHeader {
                hotkey_label: upgrade_hotkey_label,
                edit_state: upgrade_edit_state,
                special_state: upgrade_token_specialty,
                position_click_handler,
                hotkey_activate_handler,
            }
        }
    }
}

assert_component!(UpgradeSection);
