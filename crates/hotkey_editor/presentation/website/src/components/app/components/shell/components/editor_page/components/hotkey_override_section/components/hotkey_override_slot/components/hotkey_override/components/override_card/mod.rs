pub mod components;
mod model;
mod view;

pub use view::OverrideCardView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use components::alternative_state_section::AlternativeStateSection;
use components::hotkey_override_header::HotkeyOverrideHeader;
use components::tier_selector::TierSelector;
use components::upgrade_section::UpgradeSection;
use style::CLASS;
use tw_macro::assert_component;

use model::OverrideCardModel;

#[component]
pub fn OverrideCard(props: OverrideCardView) -> Element {
    let model = OverrideCardModel::from(&props);
    let OverrideCardModel {
        name_text,
        object_identity,
        hotkey_field_visibility,
        hotkey_label,
        hotkey_edit_state,
        token_specialty,
        hotkey_activate_handler,
        research_field_visibility,
        research_label,
        research_edit_state,
        research_token_specialty,
        research_activate_handler,
        information_state,
        alternative_name_text,
        alternative_control_visibility,
        alternative_hotkey_label,
        alternative_hotkey_edit_state,
        alternative_token_specialty,
        hotkey_alternative_position_click_handler,
        alternative_hotkey_activate_handler,
        upgrade_visibility,
        upgrade_hotkey_label,
        upgrade_edit_state,
        upgrade_token_specialty,
        hotkey_upgrade_position_click_handler,
        upgrade_hotkey_activate_handler,
        tier_selector_visibility,
        tier_label,
        previous_tier_handler,
        next_tier_handler,
    } = model;
    rsx! {
        div {
            class: CLASS,
            HotkeyOverrideHeader {
                name_text,
                object_identity,
                hotkey_field_visibility,
                hotkey_label,
                hotkey_edit_state,
                token_specialty,
                hotkey_activate_handler,
                research_field_visibility,
                research_label,
                research_edit_state,
                research_token_specialty,
                research_activate_handler,
                information_state,
            }
            AlternativeStateSection {
                alternative_name_text,
                alternative_control_visibility,
                alternative_hotkey_label,
                alternative_hotkey_edit_state,
                alternative_token_specialty,
                position_click_handler: hotkey_alternative_position_click_handler,
                hotkey_activate_handler: alternative_hotkey_activate_handler,
            }
            UpgradeSection {
                visibility: upgrade_visibility,
                upgrade_hotkey_label,
                upgrade_edit_state,
                upgrade_token_specialty,
                position_click_handler: hotkey_upgrade_position_click_handler,
                hotkey_activate_handler: upgrade_hotkey_activate_handler,
            }
            TierSelector {
                visibility: tier_selector_visibility,
                label: tier_label,
                previous_handler: previous_tier_handler,
                next_handler: next_tier_handler,
            }
        }
    }
}

assert_component!(OverrideCard);
