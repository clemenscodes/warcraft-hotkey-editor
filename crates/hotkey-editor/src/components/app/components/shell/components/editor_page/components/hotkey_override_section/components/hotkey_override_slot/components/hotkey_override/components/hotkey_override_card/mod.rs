pub mod components;
mod model;
mod view;

pub use view::HotkeyOverrideCardView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use components::alt_state_section::AltStateSection;
use components::hotkey_override_header::HotkeyOverrideHeader;
use components::tier_selector::TierSelector;
use components::upgrade_section::UpgradeSection;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyOverrideCardModel;

#[component]
pub fn HotkeyOverrideCard(props: HotkeyOverrideCardModel) -> Element {
    let HotkeyOverrideCardModel {
        name_text,
        object_id,
        show_hotkey_field,
        hotkey_label,
        hotkey_edit_state,
        hotkey_is_special,
        on_hotkey_activate,
        show_research_field,
        research_label,
        research_edit_state,
        research_is_special,
        on_research_activate,
        is_info_only,
        alt_name_text,
        show_alt_controls,
        alt_hotkey_label,
        alt_hotkey_edit_state,
        alt_hotkey_is_special_token,
        on_hotkey_alt_position_click,
        on_alt_hotkey_activate,
        upgrade_show,
        upgrade_hotkey_label,
        upgrade_edit_state,
        upgrade_hotkey_is_special,
        on_hotkey_upgrade_position_click,
        on_upgrade_hotkey_activate,
        show_tier_selector,
        tier_label,
        on_previous_tier,
        on_next_tier,
    } = props;
    rsx! {
        div {
            class: CLASS,
            HotkeyOverrideHeader {
                name_text,
                object_id,
                show_hotkey_field,
                hotkey_label,
                hotkey_edit_state,
                hotkey_is_special,
                on_hotkey_activate,
                show_research_field,
                research_label,
                research_edit_state,
                research_is_special,
                on_research_activate,
                is_info_only,
            }
            AltStateSection {
                alt_name_text,
                show_alt_controls,
                alt_hotkey_label,
                alt_hotkey_edit_state,
                alt_hotkey_is_special_token,
                on_position_click: on_hotkey_alt_position_click,
                on_hotkey_activate: on_alt_hotkey_activate,
            }
            UpgradeSection {
                show: upgrade_show,
                upgrade_hotkey_label,
                upgrade_edit_state,
                upgrade_hotkey_is_special,
                on_position_click: on_hotkey_upgrade_position_click,
                on_hotkey_activate: on_upgrade_hotkey_activate,
            }
            TierSelector {
                show: show_tier_selector,
                label: tier_label,
                on_previous: on_previous_tier,
                on_next: on_next_tier,
            }
        }
    }
}

assert_component!(HotkeyOverrideCard);
