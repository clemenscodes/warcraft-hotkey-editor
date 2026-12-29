use super::view::HotkeyOverrideView;
use dioxus::prelude::{Callback, EventHandler, ReadableExt, Signal, WritableExt};
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_application::slot::detail::SlotDetail;
use std::sync::Arc;

use super::presentation::{AlternativeContent, FieldVisibility, HotkeyFieldView, PickerTarget, TierResolution, TierStep};
use super::state::OverrideEditTarget;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideModel {
    pub detail: SlotDetail,
    pub active_container_slots: Arc<[SlotIdentity]>,
}

pub(super) struct HotkeyOverridePresentation {
    pub(super) name_text: String,
    pub(super) object_identity: ObjectIdentity,
    pub(super) hotkey_field_visibility: bool,
    pub(super) hotkey_label: String,
    pub(super) hotkey_edit_state: bool,
    pub(super) token_specialty: bool,
    pub(super) hotkey_activate_handler: EventHandler<()>,
    pub(super) research_field_visibility: bool,
    pub(super) research_label: String,
    pub(super) research_edit_state: bool,
    pub(super) research_token_specialty: bool,
    pub(super) research_activate_handler: EventHandler<()>,
    pub(super) information_state: bool,
    pub(super) alternative_name_text: Option<String>,
    pub(super) alternative_control_visibility: bool,
    pub(super) alternative_hotkey_label: String,
    pub(super) alternative_hotkey_edit_state: bool,
    pub(super) alternative_token_specialty: bool,
    pub(super) hotkey_alternative_position_click_handler: EventHandler<()>,
    pub(super) alternative_hotkey_activate_handler: EventHandler<()>,
    pub(super) upgrade_visibility: bool,
    pub(super) upgrade_hotkey_label: String,
    pub(super) upgrade_edit_state: bool,
    pub(super) upgrade_token_specialty: bool,
    pub(super) hotkey_upgrade_position_click_handler: EventHandler<()>,
    pub(super) upgrade_hotkey_activate_handler: EventHandler<()>,
    pub(super) tier_selector_visibility: bool,
    pub(super) tier_label: String,
    pub(super) previous_tier_handler: EventHandler<()>,
    pub(super) next_tier_handler: EventHandler<()>,
    pub(super) key_picker_visibility: bool,
    pub(super) picker_title: String,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) pick_handler: EventHandler<HotkeyToken>,
    pub(super) close_handler: EventHandler<()>,
    pub(super) alternative_display_name: String,
    pub(super) alternative_picker_slots: Arc<[SlotIdentity]>,
    pub(super) alternative_open_state: bool,
    pub(super) alternative_open_change_handler: Callback<bool>,
    pub(super) upgrade_unit_identity: Option<ObjectIdentity>,
    pub(super) upgrade_display_name: String,
    pub(super) upgrade_picker_slots: Arc<[SlotIdentity]>,
    pub(super) upgrade_open_state: bool,
    pub(super) upgrade_open_change_handler: Callback<bool>,
}

pub(super) struct OverrideEdit {
    pub(super) snapshot: Option<OverrideEditTarget>,
    pub(super) picker: PickerTarget,
    pub(super) hotkey_activate_handler: EventHandler<()>,
    pub(super) research_activate_handler: EventHandler<()>,
    pub(super) alternative_activation_handler: EventHandler<()>,
    pub(super) upgrade_activate_handler: EventHandler<()>,
    pub(super) pick_handler: EventHandler<HotkeyToken>,
    pub(super) close_handler: EventHandler<()>,
}

pub(super) struct PositionPickers {
    pub(super) alternative_open_state: Signal<bool>,
    pub(super) upgrade_open_state: Signal<bool>,
    pub(super) hotkey_alternative_position_click_handler: EventHandler<()>,
    pub(super) hotkey_upgrade_position_click_handler: EventHandler<()>,
}

pub(super) struct HotkeyOverrideInputs {
    pub(super) object_identity: ObjectIdentity,
    pub(super) upgrade_unit_identity: Option<ObjectIdentity>,
    pub(super) visibility: FieldVisibility,
    pub(super) tiers: TierResolution,
    pub(super) tier_navigation: TierStep,
    pub(super) alternative_content: AlternativeContent,
    pub(super) hotkey_view: HotkeyFieldView,
    pub(super) research_view: HotkeyFieldView,
    pub(super) alternative_view: HotkeyFieldView,
    pub(super) upgrade_view: HotkeyFieldView,
    pub(super) override_edit: OverrideEdit,
    pub(super) pickers: PositionPickers,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) alternative_display_name: String,
    pub(super) upgrade_display_name: String,
    pub(super) alternative_picker_slots: Arc<[SlotIdentity]>,
    pub(super) upgrade_picker_slots: Arc<[SlotIdentity]>,
}

impl From<HotkeyOverrideInputs> for HotkeyOverridePresentation {
    fn from(inputs: HotkeyOverrideInputs) -> Self {
        let HotkeyOverrideInputs {
            object_identity,
            upgrade_unit_identity,
            visibility,
            tiers,
            tier_navigation,
            alternative_content,
            hotkey_view,
            research_view,
            alternative_view,
            upgrade_view,
            override_edit,
            pickers,
            picker_rows,
            alternative_display_name,
            upgrade_display_name,
            alternative_picker_slots,
            upgrade_picker_slots,
        } = inputs;
        let alternative_open_state = *pickers.alternative_open_state.read();
        let upgrade_open_state = *pickers.upgrade_open_state.read();
        let mut alternative_open_signal = pickers.alternative_open_state;
        let alternative_open_change_handler = Callback::new(move |value: bool| {
            alternative_open_signal.set(value)
        });
        let mut upgrade_open_signal = pickers.upgrade_open_state;
        let upgrade_open_change_handler = Callback::new(move |value: bool| {
            upgrade_open_signal.set(value)
        });
        Self {
            name_text: tiers.active_tier_name,
            object_identity,
            hotkey_field_visibility: visibility.hotkey_field_visibility,
            hotkey_label: hotkey_view.label,
            hotkey_edit_state: hotkey_view.edit_state,
            token_specialty: hotkey_view.special_state,
            hotkey_activate_handler: override_edit.hotkey_activate_handler,
            research_field_visibility: visibility.research_field_visibility,
            research_label: research_view.label,
            research_edit_state: research_view.edit_state,
            research_token_specialty: research_view.special_state,
            research_activate_handler: override_edit.research_activate_handler,
            information_state: visibility.information_state,
            alternative_name_text: alternative_content.name_text,
            alternative_control_visibility: visibility.alternative_control_visibility,
            alternative_hotkey_label: alternative_view.label,
            alternative_hotkey_edit_state: alternative_view.edit_state,
            alternative_token_specialty: alternative_view.special_state,
            hotkey_alternative_position_click_handler: pickers
                .hotkey_alternative_position_click_handler,
            alternative_hotkey_activate_handler: override_edit.alternative_activation_handler,
            upgrade_visibility: visibility.upgrade_visibility,
            upgrade_hotkey_label: upgrade_view.label,
            upgrade_edit_state: upgrade_view.edit_state,
            upgrade_token_specialty: upgrade_view.special_state,
            hotkey_upgrade_position_click_handler: pickers.hotkey_upgrade_position_click_handler,
            upgrade_hotkey_activate_handler: override_edit.upgrade_activate_handler,
            tier_selector_visibility: tiers.tier_selector_visibility,
            tier_label: tiers.tier_label,
            previous_tier_handler: tier_navigation.previous_tier_handler,
            next_tier_handler: tier_navigation.next_tier_handler,
            key_picker_visibility: override_edit.picker.open_state,
            picker_title: override_edit.picker.title,
            picker_rows,
            pick_handler: override_edit.pick_handler,
            close_handler: override_edit.close_handler,
            alternative_display_name,
            alternative_picker_slots,
            alternative_open_state,
            alternative_open_change_handler,
            upgrade_unit_identity,
            upgrade_display_name,
            upgrade_picker_slots,
            upgrade_open_state,
            upgrade_open_change_handler,
        }
    }
}

impl From<&HotkeyOverrideView> for HotkeyOverrideModel {
    fn from(view: &HotkeyOverrideView) -> Self {
        let HotkeyOverrideView {
            detail,
            active_container_slots,
        } = view.clone();
        Self {
            detail,
            active_container_slots,
        }
    }
}

impl Layer for HotkeyOverrideModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideModel {
    type View = HotkeyOverrideView;
}
