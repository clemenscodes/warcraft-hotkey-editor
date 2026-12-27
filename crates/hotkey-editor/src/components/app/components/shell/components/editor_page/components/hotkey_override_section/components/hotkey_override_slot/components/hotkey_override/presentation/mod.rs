use super::model::{OverrideEditing, PositionPickers, HotkeyOverrideInputs, HotkeyOverrideModel, HotkeyOverridePresentation};
use super::state::OverrideEditTarget;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::{KeyPickerCell, KeyPickerCellState};
use crate::services::customkeys::context::use_custom_keys_service;
use crate::services::customkeys::context::use_loaded_keys;
use crate::services::customkeys::hotkey_override;
use crate::services::editor_state::context::use_editor_state;
use crate::services::grid_layout::context::use_grid_layout;
use dioxus::prelude::{EventHandler, ReadableExt, Signal, WritableExt, use_effect, use_signal};
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_slot::SlotIdentity;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, HotkeyTarget};
use keybind_core_hotkey::HotkeyToken;
use hotkey_editor_application::game_reference::GameReference;
use keybind_application::grid::TierSelection;
use keybind_application::slot::detail::{DetailMark, SlotDetail};
use warcraft_core_key::letter::Letter;
use warcraft_core_key::mouse::MouseButton;
use warcraft_core_text::description::Description;
use warcraft_core_text::line::TextLines;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct OverrideTokens {
    pub(super) hotkey: Option<HotkeyToken>,
    pub(super) research: Option<HotkeyToken>,
    pub(super) alt: Option<HotkeyToken>,
    pub(super) upgrade: Option<HotkeyToken>,
}

pub(super) struct OverrideTokensInputs<'a> {
    pub(super) detail: &'a SlotDetail,
    pub(super) layout: GridLayout,
}

impl From<OverrideTokensInputs<'_>> for OverrideTokens {
    fn from(inputs: OverrideTokensInputs<'_>) -> Self {
        let OverrideTokensInputs { detail, layout } = inputs;
        let hotkey = detail.maybe_effective_token(&layout);
        let research = detail.maybe_effective_research_token(&layout);
        let alt = detail
            .maybe_off_state()
            .and_then(|off_state| off_state.maybe_hotkey_token());
        let upgrade = detail
            .maybe_replacement()
            .and_then(|replacement| replacement.maybe_hotkey_token());
        Self {
            hotkey,
            research,
            alt,
            upgrade,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct AltContent {
    pub(super) name_text: Option<String>,
    pub(super) description_lines: Vec<String>,
}

impl From<&SlotDetail> for AltContent {
    fn from(detail: &SlotDetail) -> Self {
        let off_state = detail.maybe_off_state();
        let name_text = off_state.and_then(|off_state| off_state.maybe_name().map(str::to_owned));
        let ubertip = off_state.and_then(|off_state| off_state.maybe_ubertip());
        let description_lines = ubertip
            .map(|ubertip| {
                TextLines::from(&Description::from(ubertip))
                    .into_iter()
                    .collect()
            })
            .unwrap_or_default();
        Self {
            name_text,
            description_lines,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct FieldVisibility {
    pub(super) show_hotkey_field: bool,
    pub(super) show_research_field: bool,
    pub(super) show_alt_controls: bool,
    pub(super) upgrade_show: bool,
    pub(super) is_info_only: bool,
}

pub(super) struct FieldVisibilityInputs<'a> {
    pub(super) detail: &'a SlotDetail,
    pub(super) is_research_context: bool,
    pub(super) alt_content: &'a AltContent,
}

impl From<FieldVisibilityInputs<'_>> for FieldVisibility {
    fn from(inputs: FieldVisibilityInputs<'_>) -> Self {
        let FieldVisibilityInputs {
            detail,
            is_research_context,
            alt_content,
        } = inputs;
        let show_hotkey_field = !detail.has_mark(DetailMark::PassiveIcon)
            && (!is_research_context || detail.has_command());
        let show_research_field = !detail.has_command()
            && is_research_context
            && !detail.has_mark(DetailMark::InformationPurpose);
        let has_alt_state =
            alt_content.name_text.is_some() || !alt_content.description_lines.is_empty();
        let show_alt_controls = has_alt_state && !is_research_context && !detail.has_command();
        let upgrade_show = detail
            .maybe_replacement()
            .map(|replacement| replacement.unit())
            .is_some()
            && !is_research_context;
        let is_info_only = detail.has_mark(DetailMark::InformationPurpose);
        Self {
            show_hotkey_field,
            show_research_field,
            show_alt_controls,
            upgrade_show,
            is_info_only,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct TierResolution {
    pub(super) active_tier_name: String,
    pub(super) show_tier_selector: bool,
    pub(super) tier_label: String,
    pub(super) total_tier_count: usize,
}

pub(super) struct TierStepping {
    pub(super) on_previous_tier: EventHandler<()>,
    pub(super) on_next_tier: EventHandler<()>,
}

pub(super) struct TierSteppingInputs {
    pub(super) object_id: ObjectIdentity,
    pub(super) total_tier_count: usize,
    pub(super) tier_overrides: Signal<TierSelection>,
}

impl From<TierSteppingInputs> for TierStepping {
    fn from(inputs: TierSteppingInputs) -> Self {
        let TierSteppingInputs {
            object_id,
            total_tier_count,
            tier_overrides,
        } = inputs;
        let tier_count = total_tier_count.max(1);
        let mut previous_overrides = tier_overrides;
        let on_previous_tier = EventHandler::new(move |()| {
            let overrides = previous_overrides.peek().clone();
            let present_index = overrides.tier_index(object_id);
            let previous_index = (present_index + tier_count - 1) % tier_count;
            previous_overrides.set(overrides.set_tier_index(object_id, previous_index));
        });
        let mut next_overrides = tier_overrides;
        let on_next_tier = EventHandler::new(move |()| {
            let overrides = next_overrides.peek().clone();
            let present_index = overrides.tier_index(object_id);
            let next_index = (present_index + 1) % tier_count;
            next_overrides.set(overrides.set_tier_index(object_id, next_index));
        });
        Self {
            on_previous_tier,
            on_next_tier,
        }
    }
}

pub(super) struct TierResolutionInputs<'a> {
    pub(super) detail: &'a SlotDetail,
    pub(super) stored_tier_index: usize,
}

impl From<TierResolutionInputs<'_>> for TierResolution {
    fn from(inputs: TierResolutionInputs<'_>) -> Self {
        let TierResolutionInputs {
            detail,
            stored_tier_index,
        } = inputs;
        let ubertip_count = detail.levels().ubertips().len();
        let name_count = detail.levels().names().len();
        let icon_count = detail.levels().icon_count();
        let total_tier_count = ubertip_count.max(name_count).max(icon_count);
        let active_tier_index = if total_tier_count <= 1 {
            0
        } else {
            stored_tier_index.min(total_tier_count - 1)
        };
        let has_multiple_tiers = total_tier_count > 1;
        let active_tier_name = if has_multiple_tiers {
            detail
                .levels()
                .names()
                .get(active_tier_index)
                .cloned()
                .unwrap_or_else(|| detail.name().to_string())
        } else {
            detail.name().to_string()
        };
        let level_text = active_tier_index + 1;
        let tier_label = format!("Level {level_text} of {total_tier_count}");
        Self {
            active_tier_name,
            show_tier_selector: has_multiple_tiers,
            tier_label,
            total_tier_count,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct HotkeyFieldView {
    pub(super) label: String,
    pub(super) is_special: bool,
    pub(super) edit_state: bool,
}

impl From<(Option<HotkeyToken>, bool)> for HotkeyFieldView {
    fn from((token, edit_state): (Option<HotkeyToken>, bool)) -> Self {
        let display = token.map(|token| token.to_string()).unwrap_or_default();
        let label = if display.is_empty() {
            String::from("\u{2013}")
        } else {
            display
        };
        let is_special = token
            .map(|token| token.maybe_letter().is_none())
            .unwrap_or(false);
        Self {
            label,
            is_special,
            edit_state,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct PickerTarget {
    pub(super) open: bool,
    pub(super) is_research_context: bool,
    pub(super) current_token: Option<HotkeyToken>,
    pub(super) effective_object_id: ObjectIdentity,
    pub(super) title: String,
}

pub(super) struct PickerTargetInputs<'a> {
    pub(super) snapshot: Option<OverrideEditTarget>,
    pub(super) tokens: &'a OverrideTokens,
    pub(super) object_id: ObjectIdentity,
    pub(super) upgrade_unit_id: Option<ObjectIdentity>,
}

impl From<PickerTargetInputs<'_>> for PickerTarget {
    fn from(inputs: PickerTargetInputs<'_>) -> Self {
        let PickerTargetInputs {
            snapshot,
            tokens,
            object_id,
            upgrade_unit_id,
        } = inputs;
        let open = snapshot.is_some();
        let is_research_context = matches!(snapshot, Some(OverrideEditTarget::ResearchHotkey));
        let current_token = match snapshot {
            Some(OverrideEditTarget::Hotkey) => tokens.hotkey,
            Some(OverrideEditTarget::ResearchHotkey) => tokens.research,
            Some(OverrideEditTarget::AltHotkey) => tokens.alt,
            Some(OverrideEditTarget::UpgradeHotkey) => tokens.upgrade,
            None => None,
        };
        let is_upgrade = matches!(snapshot, Some(OverrideEditTarget::UpgradeHotkey));
        let effective_object_id = if is_upgrade {
            upgrade_unit_id.unwrap_or(object_id)
        } else {
            object_id
        };
        let title = match snapshot {
            Some(OverrideEditTarget::ResearchHotkey) => String::from("Pick a research hotkey"),
            _ => String::from("Pick a hotkey"),
        };
        Self {
            open,
            is_research_context,
            current_token,
            effective_object_id,
            title,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct PickerContext {
    pub(super) layout: GridLayout,
    pub(super) container_slots: Rc<[SlotIdentity]>,
    pub(super) target_object_id: ObjectIdentity,
    pub(super) current_token: Option<HotkeyToken>,
    pub(super) is_research_context: bool,
}

#[derive(Clone, PartialEq)]
pub(super) struct PickerBoard {
    pub(super) rows: Vec<Vec<KeyPickerCell>>,
}

impl PickerBoard {
    pub(super) fn build(
        game_reference: &GameReference,
        context: &PickerContext,
        custom_keys: Option<&CustomKeys>,
    ) -> Self {
        let container = &context.container_slots;
        let layout = context.layout;
        let is_research_context = context.is_research_context;
        let target = context.target_object_id;
        let rows = picker_rows()
            .iter()
            .map(|row| {
                row.iter()
                    .map(|token| {
                        let token_value = *token;
                        let state = if Some(token_value) == context.current_token {
                            KeyPickerCellState::Current
                        } else if let Some(conflict) = hotkey_override::detect_conflict(
                            game_reference,
                            container,
                            target,
                            token_value,
                            custom_keys,
                            layout,
                            is_research_context,
                        ) {
                            let display_name = conflict.slot_name().text().to_owned();
                            KeyPickerCellState::Conflict { display_name }
                        } else {
                            KeyPickerCellState::Available
                        };
                        KeyPickerCell::from((token_value, state))
                    })
                    .collect()
            })
            .collect();
        Self { rows }
    }

    pub(super) fn into_rows(self) -> Vec<Vec<KeyPickerCell>> {
        self.rows
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct OverridePickerSlots {
    pub(super) slots: Rc<[SlotIdentity]>,
}

impl OverridePickerSlots {
    pub(super) fn alt(object_id: ObjectIdentity, container: &[SlotIdentity]) -> Self {
        let mut slot_ids: Vec<SlotIdentity> = Vec::with_capacity(container.len() + 1);
        let off_state_slot = SlotIdentity::OffState {
            ability_identity: AbilityIdentity::from(object_id),
        };
        slot_ids.push(off_state_slot);
        for slot in container.iter() {
            if let SlotIdentity::Ability { ability_identity } = slot
                && ability_identity.object_identity() == object_id
            {
                continue;
            }
            slot_ids.push(*slot);
        }
        let slots = Rc::from(slot_ids);
        Self { slots }
    }

    pub(super) fn upgrade(
        upgrade_id: ObjectIdentity,
        base_object_id: ObjectIdentity,
        container: &[SlotIdentity],
    ) -> Self {
        let mut slot_ids: Vec<SlotIdentity> = Vec::with_capacity(container.len() + 1);
        let upgrade_slot = SlotIdentity::Ability {
            ability_identity: AbilityIdentity::from(upgrade_id),
        };
        slot_ids.push(upgrade_slot);
        for slot in container.iter() {
            if let SlotIdentity::Ability { ability_identity } = slot
                && ability_identity.object_identity() == base_object_id
            {
                continue;
            }
            slot_ids.push(*slot);
        }
        let slots = Rc::from(slot_ids);
        Self { slots }
    }

    pub(super) fn into_slots(self) -> Rc<[SlotIdentity]> {
        self.slots
    }
}

const LETTER_ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

fn picker_rows() -> Vec<Vec<HotkeyToken>> {
    let letter_rows = LETTER_ROWS.iter().map(|letter_row| {
        let letters = letter_row.chars().flat_map(Letter::try_from);
        letters.map(HotkeyToken::from).collect()
    });
    let special_row = vec![
        HotkeyToken::EscapeKey,
        HotkeyToken::from(MouseButton::BackButton),
        HotkeyToken::from(MouseButton::ForwardButton),
    ];
    letter_rows.chain([special_row]).collect()
}

fn use_override_editing(
    props: &HotkeyOverrideModel,
    visibility: &FieldVisibility,
    tokens: &OverrideTokens,
) -> OverrideEditing {
    let detail = props.detail.clone();
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let editor = use_editor_state();
    let custom_keys_service = use_custom_keys_service();
    let active_container_slots = props.active_container_slots.clone();
    let mut editing_target = use_signal::<Option<OverrideEditTarget>>(|| None);
    let mut hotkey_assign_request = editor.hotkey_assign_request();
    let hotkey_field_available = visibility.show_hotkey_field;
    let research_field_available = visibility.show_research_field;
    use_effect(move || {
        if !*hotkey_assign_request.read() {
            return;
        }
        if hotkey_field_available {
            editing_target.set(Some(OverrideEditTarget::Hotkey));
        } else if research_field_available {
            editing_target.set(Some(OverrideEditTarget::ResearchHotkey));
        }
        hotkey_assign_request.set(false);
    });

    let snapshot = *editing_target.read();
    let object_id = detail.object_identity();
    let upgrade_unit_id = detail
        .maybe_replacement()
        .map(|replacement| replacement.unit());
    let is_off_state = detail.has_off_slot();
    let is_command = detail.has_command();
    let picker_inputs = PickerTargetInputs {
        snapshot,
        tokens,
        object_id,
        upgrade_unit_id,
    };
    let picker = PickerTarget::from(picker_inputs);

    let on_hotkey_activate =
        EventHandler::new(move |_: ()| editing_target.set(Some(OverrideEditTarget::Hotkey)));
    let on_research_activate = EventHandler::new(move |_: ()| {
        editing_target.set(Some(OverrideEditTarget::ResearchHotkey))
    });
    let on_alt_activate =
        EventHandler::new(move |_: ()| editing_target.set(Some(OverrideEditTarget::AltHotkey)));
    let on_upgrade_activate =
        EventHandler::new(move |_: ()| editing_target.set(Some(OverrideEditTarget::UpgradeHotkey)));
    let on_close = EventHandler::new(move |_: ()| editing_target.set(None));

    let picker_active_container = active_container_slots.clone();
    let picker_object_id = picker.effective_object_id;
    let on_pick = EventHandler::new(move |token: HotkeyToken| {
        let Some(active_target) = *editing_target.read() else {
            return;
        };
        let layout_snapshot_for_check = *grid_layout.peek();
        let is_research_check = matches!(active_target, OverrideEditTarget::ResearchHotkey);
        let read_guard = loaded_keys.peek();
        let custom_keys_ref = read_guard.as_ref();
        let conflict = hotkey_override::detect_conflict(
            &custom_keys_service.game_reference(),
            &picker_active_container,
            picker_object_id,
            token,
            custom_keys_ref,
            layout_snapshot_for_check,
            is_research_check,
        );
        drop(read_guard);
        if conflict.is_some() {
            return;
        }
        let picker_ability = AbilityIdentity::from(picker_object_id);
        let hotkey_target = match active_target {
            OverrideEditTarget::Hotkey if is_off_state => {
                HotkeyTarget::from((picker_ability, ButtonRole::OffButton))
            }
            OverrideEditTarget::Hotkey if is_command => HotkeyTarget::from(picker_object_id),
            OverrideEditTarget::Hotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::OnButton))
            }
            OverrideEditTarget::ResearchHotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::ResearchButton))
            }
            OverrideEditTarget::AltHotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::OffButton))
            }
            OverrideEditTarget::UpgradeHotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::OnButton))
            }
        };
        let selected_token = Some(token);
        custom_keys_service.override_hotkey(hotkey_target, selected_token);
        editing_target.set(None);
    });

    OverrideEditing {
        snapshot,
        picker,
        on_hotkey_activate,
        on_research_activate,
        on_alt_activate,
        on_upgrade_activate,
        on_pick,
        on_close,
    }
}

fn use_position_pickers() -> PositionPickers {
    let alt_open = use_signal::<bool>(|| false);
    let upgrade_open = use_signal::<bool>(|| false);
    let mut alt_open_for_click = alt_open;
    let on_hotkey_alt_position_click = EventHandler::new(move |_: ()| alt_open_for_click.set(true));
    let mut upgrade_open_for_click = upgrade_open;
    let on_hotkey_upgrade_position_click =
        EventHandler::new(move |_: ()| upgrade_open_for_click.set(true));
    PositionPickers {
        alt_open,
        upgrade_open,
        on_hotkey_alt_position_click,
        on_hotkey_upgrade_position_click,
    }
}

pub(super) fn use_hotkey_override(props: &HotkeyOverrideModel) -> HotkeyOverridePresentation {
    let detail = props.detail.clone();
    let custom_keys_service = use_custom_keys_service();
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let editor = use_editor_state();
    let tier_overrides = editor.tier_overrides();
    let is_research_context = *editor.selected_from_research().read();
    let layout_snapshot = *grid_layout.read();
    let object_id = detail.object_identity();
    let upgrade_unit_id = detail
        .maybe_replacement()
        .map(|replacement| replacement.unit());

    let tokens_inputs = OverrideTokensInputs {
        detail: &detail,
        layout: layout_snapshot,
    };
    let tokens = OverrideTokens::from(tokens_inputs);
    let alt_content = AltContent::from(&detail);
    let visibility_inputs = FieldVisibilityInputs {
        detail: &detail,
        is_research_context,
        alt_content: &alt_content,
    };
    let visibility = FieldVisibility::from(visibility_inputs);
    let stored_tier_index = tier_overrides.read().tier_index(object_id);
    let tier_inputs = TierResolutionInputs {
        detail: &detail,
        stored_tier_index,
    };
    let tiers = TierResolution::from(tier_inputs);
    let stepping_inputs = TierSteppingInputs {
        object_id,
        total_tier_count: tiers.total_tier_count,
        tier_overrides,
    };
    let tier_navigation = TierStepping::from(stepping_inputs);

    let override_edit = use_override_editing(props, &visibility, &tokens);
    let pickers = use_position_pickers();

    let hotkey_edit_state = override_edit.snapshot == Some(OverrideEditTarget::Hotkey);
    let research_edit_state = override_edit.snapshot == Some(OverrideEditTarget::ResearchHotkey);
    let alt_edit_state = override_edit.snapshot == Some(OverrideEditTarget::AltHotkey);
    let upgrade_edit_state = override_edit.snapshot == Some(OverrideEditTarget::UpgradeHotkey);
    let hotkey_view = HotkeyFieldView::from((tokens.hotkey, hotkey_edit_state));
    let research_view = HotkeyFieldView::from((tokens.research, research_edit_state));
    let alt_view = HotkeyFieldView::from((tokens.alt, alt_edit_state));
    let upgrade_view = HotkeyFieldView::from((tokens.upgrade, upgrade_edit_state));

    let picker_rows = if override_edit.picker.open {
        let container_slots = props.active_container_slots.clone();
        let picker_context = PickerContext {
            layout: layout_snapshot,
            container_slots,
            target_object_id: override_edit.picker.effective_object_id,
            current_token: override_edit.picker.current_token,
            is_research_context: override_edit.picker.is_research_context,
        };
        let read_guard = loaded_keys.read();
        let custom_keys = read_guard.as_ref();
        let board = PickerBoard::build(
            &custom_keys_service.game_reference(),
            &picker_context,
            custom_keys,
        );
        board.into_rows()
    } else {
        Vec::new()
    };

    let alt_picker_visible = *pickers.alt_open.read();
    let upgrade_picker_visible = *pickers.upgrade_open.read();
    let alt_display_name = detail
        .maybe_off_state()
        .and_then(|off_state| off_state.maybe_name())
        .map(str::to_owned)
        .unwrap_or_else(|| detail.name().to_string());
    let upgrade_display_name = detail
        .maybe_replacement()
        .and_then(|replacement| replacement.maybe_name())
        .map(str::to_owned)
        .unwrap_or_else(|| String::from("Upgraded form"));
    let alt_picker_slots = if alt_picker_visible {
        let built = OverridePickerSlots::alt(object_id, &props.active_container_slots);
        built.into_slots()
    } else {
        OverridePickerSlots::default().into_slots()
    };
    let upgrade_picker_slots = match (upgrade_picker_visible, upgrade_unit_id) {
        (true, Some(upgrade_id)) => {
            let built =
                OverridePickerSlots::upgrade(upgrade_id, object_id, &props.active_container_slots);
            built.into_slots()
        }
        _ => OverridePickerSlots::default().into_slots(),
    };

    let inputs = HotkeyOverrideInputs {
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
    };
    HotkeyOverridePresentation::from(inputs)
}
