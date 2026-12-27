use super::view::HotkeyOverrideView;
use dioxus::prelude::{Callback, EventHandler, Props, ReadableExt, Signal, WritableExt};
use keybind_application::slot::detail::SlotDetail;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

use super::presentation::{AltContent, FieldVisibility, HotkeyFieldView, PickerTarget, TierResolution, TierStepping};
use super::state::OverrideEditTarget;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideModel {
    pub detail: SlotDetail,
    pub active_container_slots: Rc<[SlotIdentity]>,
}

pub(super) struct HotkeyOverridePresentation {
    pub(super) name_text: String,
    pub(super) object_id: ObjectIdentity,
    pub(super) show_hotkey_field: bool,
    pub(super) hotkey_label: String,
    pub(super) hotkey_edit_state: bool,
    pub(super) hotkey_is_special: bool,
    pub(super) on_hotkey_activate: EventHandler<()>,
    pub(super) show_research_field: bool,
    pub(super) research_label: String,
    pub(super) research_edit_state: bool,
    pub(super) research_is_special: bool,
    pub(super) on_research_activate: EventHandler<()>,
    pub(super) is_info_only: bool,
    pub(super) alt_name_text: Option<String>,
    pub(super) show_alt_controls: bool,
    pub(super) alt_hotkey_label: String,
    pub(super) alt_hotkey_edit_state: bool,
    pub(super) alt_hotkey_is_special_token: bool,
    pub(super) on_hotkey_alt_position_click: EventHandler<()>,
    pub(super) on_alt_hotkey_activate: EventHandler<()>,
    pub(super) upgrade_show: bool,
    pub(super) upgrade_hotkey_label: String,
    pub(super) upgrade_edit_state: bool,
    pub(super) upgrade_hotkey_is_special: bool,
    pub(super) on_hotkey_upgrade_position_click: EventHandler<()>,
    pub(super) on_upgrade_hotkey_activate: EventHandler<()>,
    pub(super) show_tier_selector: bool,
    pub(super) tier_label: String,
    pub(super) on_previous_tier: EventHandler<()>,
    pub(super) on_next_tier: EventHandler<()>,
    pub(super) key_picker_visible: bool,
    pub(super) picker_title: String,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) on_pick: EventHandler<HotkeyToken>,
    pub(super) on_close: EventHandler<()>,
    pub(super) alt_display_name: String,
    pub(super) alt_picker_slots: Rc<[SlotIdentity]>,
    pub(super) alt_open: bool,
    pub(super) on_alt_open_change: Callback<bool>,
    pub(super) upgrade_unit_id: Option<ObjectIdentity>,
    pub(super) upgrade_display_name: String,
    pub(super) upgrade_picker_slots: Rc<[SlotIdentity]>,
    pub(super) upgrade_open: bool,
    pub(super) on_upgrade_open_change: Callback<bool>,
}

pub(super) struct OverrideEditing {
    pub(super) snapshot: Option<OverrideEditTarget>,
    pub(super) picker: PickerTarget,
    pub(super) on_hotkey_activate: EventHandler<()>,
    pub(super) on_research_activate: EventHandler<()>,
    pub(super) on_alt_activate: EventHandler<()>,
    pub(super) on_upgrade_activate: EventHandler<()>,
    pub(super) on_pick: EventHandler<HotkeyToken>,
    pub(super) on_close: EventHandler<()>,
}

pub(super) struct PositionPickers {
    pub(super) alt_open: Signal<bool>,
    pub(super) upgrade_open: Signal<bool>,
    pub(super) on_hotkey_alt_position_click: EventHandler<()>,
    pub(super) on_hotkey_upgrade_position_click: EventHandler<()>,
}

pub(super) struct HotkeyOverrideInputs {
    pub(super) object_id: ObjectIdentity,
    pub(super) upgrade_unit_id: Option<ObjectIdentity>,
    pub(super) visibility: FieldVisibility,
    pub(super) tiers: TierResolution,
    pub(super) tier_navigation: TierStepping,
    pub(super) alt_content: AltContent,
    pub(super) hotkey_view: HotkeyFieldView,
    pub(super) research_view: HotkeyFieldView,
    pub(super) alt_view: HotkeyFieldView,
    pub(super) upgrade_view: HotkeyFieldView,
    pub(super) override_edit: OverrideEditing,
    pub(super) pickers: PositionPickers,
    pub(super) picker_rows: Vec<Vec<KeyPickerCell>>,
    pub(super) alt_display_name: String,
    pub(super) upgrade_display_name: String,
    pub(super) alt_picker_slots: Rc<[SlotIdentity]>,
    pub(super) upgrade_picker_slots: Rc<[SlotIdentity]>,
}

impl From<HotkeyOverrideInputs> for HotkeyOverridePresentation {
    fn from(inputs: HotkeyOverrideInputs) -> Self {
        let HotkeyOverrideInputs {
            object_id,
            upgrade_unit_id,
            visibility,
            tiers,
            tier_navigation,
            alt_content,
            hotkey_view,
            research_view,
            alt_view,
            upgrade_view,
            override_edit,
            pickers,
            picker_rows,
            alt_display_name,
            upgrade_display_name,
            alt_picker_slots,
            upgrade_picker_slots,
        } = inputs;
        let alt_open = *pickers.alt_open.read();
        let upgrade_open = *pickers.upgrade_open.read();
        let mut alt_open_signal = pickers.alt_open;
        let on_alt_open_change = Callback::new(move |value: bool| alt_open_signal.set(value));
        let mut upgrade_open_signal = pickers.upgrade_open;
        let on_upgrade_open_change =
            Callback::new(move |value: bool| upgrade_open_signal.set(value));
        Self {
            name_text: tiers.active_tier_name,
            object_id,
            show_hotkey_field: visibility.show_hotkey_field,
            hotkey_label: hotkey_view.label,
            hotkey_edit_state: hotkey_view.edit_state,
            hotkey_is_special: hotkey_view.is_special,
            on_hotkey_activate: override_edit.on_hotkey_activate,
            show_research_field: visibility.show_research_field,
            research_label: research_view.label,
            research_edit_state: research_view.edit_state,
            research_is_special: research_view.is_special,
            on_research_activate: override_edit.on_research_activate,
            is_info_only: visibility.is_info_only,
            alt_name_text: alt_content.name_text,
            show_alt_controls: visibility.show_alt_controls,
            alt_hotkey_label: alt_view.label,
            alt_hotkey_edit_state: alt_view.edit_state,
            alt_hotkey_is_special_token: alt_view.is_special,
            on_hotkey_alt_position_click: pickers.on_hotkey_alt_position_click,
            on_alt_hotkey_activate: override_edit.on_alt_activate,
            upgrade_show: visibility.upgrade_show,
            upgrade_hotkey_label: upgrade_view.label,
            upgrade_edit_state: upgrade_view.edit_state,
            upgrade_hotkey_is_special: upgrade_view.is_special,
            on_hotkey_upgrade_position_click: pickers.on_hotkey_upgrade_position_click,
            on_upgrade_hotkey_activate: override_edit.on_upgrade_activate,
            show_tier_selector: tiers.show_tier_selector,
            tier_label: tiers.tier_label,
            on_previous_tier: tier_navigation.on_previous_tier,
            on_next_tier: tier_navigation.on_next_tier,
            key_picker_visible: override_edit.picker.open,
            picker_title: override_edit.picker.title,
            picker_rows,
            on_pick: override_edit.on_pick,
            on_close: override_edit.on_close,
            alt_display_name,
            alt_picker_slots,
            alt_open,
            on_alt_open_change,
            upgrade_unit_id,
            upgrade_display_name,
            upgrade_picker_slots,
            upgrade_open,
            on_upgrade_open_change,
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
