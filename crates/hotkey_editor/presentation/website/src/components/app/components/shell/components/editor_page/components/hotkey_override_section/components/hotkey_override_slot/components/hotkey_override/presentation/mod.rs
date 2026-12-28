use super::model::{OverrideEdit, PositionPickers, HotkeyOverrideInputs, HotkeyOverrideModel, HotkeyOverridePresentation};
use super::state::OverrideEditTarget;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::{KeyPickerCell, KeyPickerCellState};
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::custom_keys::context::use_loaded_keys;
use crate::services::custom_keys::hotkey_override;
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
    pub(super) alternative: Option<HotkeyToken>,
    pub(super) upgrade: Option<HotkeyToken>,
}

pub(super) struct OverrideTokensInputs<'frame> {
    pub(super) detail: &'frame SlotDetail,
    pub(super) layout: GridLayout,
}

impl From<OverrideTokensInputs<'_>> for OverrideTokens {
    fn from(inputs: OverrideTokensInputs<'_>) -> Self {
        let OverrideTokensInputs { detail, layout } = inputs;
        let hotkey = detail.maybe_effective_token(&layout);
        let research = detail.maybe_effective_research_token(&layout);
        let alternative = detail
            .maybe_off_state()
            .and_then(|off_state| off_state.maybe_hotkey_token());
        let upgrade = detail
            .maybe_replacement()
            .and_then(|replacement| replacement.maybe_hotkey_token());
        Self {
            hotkey,
            research,
            alternative,
            upgrade,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct AlternativeContent {
    pub(super) name_text: Option<String>,
    pub(super) description_lines: Vec<String>,
}

impl From<&SlotDetail> for AlternativeContent {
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
    pub(super) hotkey_field_visibility: bool,
    pub(super) research_field_visibility: bool,
    pub(super) alternative_control_visibility: bool,
    pub(super) upgrade_visibility: bool,
    pub(super) information_state: bool,
}

pub(super) struct FieldVisibilityInputs<'frame> {
    pub(super) detail: &'frame SlotDetail,
    pub(super) is_research_context: bool,
    pub(super) alternative_content: &'frame AlternativeContent,
}

impl From<FieldVisibilityInputs<'_>> for FieldVisibility {
    fn from(inputs: FieldVisibilityInputs<'_>) -> Self {
        let FieldVisibilityInputs {
            detail,
            is_research_context,
            alternative_content,
        } = inputs;
        let hotkey_field_visibility = !detail.has_mark(DetailMark::PassiveIcon)
            && (!is_research_context || detail.has_command());
        let research_field_visibility = !detail.has_command()
            && is_research_context
            && !detail.has_mark(DetailMark::InformationPurpose);
        let has_alternative_state = alternative_content.name_text.is_some()
            || !alternative_content.description_lines.is_empty();
        let alternative_control_visibility = has_alternative_state
            && !is_research_context
            && !detail.has_command();
        let upgrade_visibility = detail
            .maybe_replacement()
            .map(|replacement| replacement.unit())
            .is_some()
            && !is_research_context;
        let information_state = detail.has_mark(DetailMark::InformationPurpose);
        Self {
            hotkey_field_visibility,
            research_field_visibility,
            alternative_control_visibility,
            upgrade_visibility,
            information_state,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct TierResolution {
    pub(super) active_tier_name: String,
    pub(super) tier_selector_visibility: bool,
    pub(super) tier_label: String,
    pub(super) total_tier_count: usize,
}

pub(super) struct TierStep {
    pub(super) previous_tier_handler: EventHandler<()>,
    pub(super) next_tier_handler: EventHandler<()>,
}

pub(super) struct TierStepInputs {
    pub(super) object_identity: ObjectIdentity,
    pub(super) total_tier_count: usize,
    pub(super) tier_overrides: Signal<TierSelection>,
}

impl From<TierStepInputs> for TierStep {
    fn from(inputs: TierStepInputs) -> Self {
        let TierStepInputs {
            object_identity,
            total_tier_count,
            tier_overrides,
        } = inputs;
        let tier_count = total_tier_count.max(1);
        let mut previous_overrides = tier_overrides;
        let previous_tier_handler = EventHandler::new(move |()| {
            let overrides = previous_overrides.peek().clone();
            let present_index = overrides.tier_index(object_identity);
            let previous_index = (present_index + tier_count - 1) % tier_count;
            previous_overrides.set(overrides.set_tier_index(object_identity, previous_index));
        });
        let mut next_overrides = tier_overrides;
        let next_tier_handler = EventHandler::new(move |()| {
            let overrides = next_overrides.peek().clone();
            let present_index = overrides.tier_index(object_identity);
            let next_index = (present_index + 1) % tier_count;
            next_overrides.set(overrides.set_tier_index(object_identity, next_index));
        });
        Self {
            previous_tier_handler,
            next_tier_handler,
        }
    }
}

pub(super) struct TierResolutionInputs<'frame> {
    pub(super) detail: &'frame SlotDetail,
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
        let has_tier_choice = total_tier_count > 1;
        let active_tier_name = if has_tier_choice {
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
            tier_selector_visibility: has_tier_choice,
            tier_label,
            total_tier_count,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct HotkeyFieldView {
    pub(super) label: String,
    pub(super) special_state: bool,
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
        let special_state = token
            .map(|token| token.maybe_letter().is_none())
            .unwrap_or(false);
        Self {
            label,
            special_state,
            edit_state,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct PickerTarget {
    pub(super) open_state: bool,
    pub(super) is_research_context: bool,
    pub(super) current_token: Option<HotkeyToken>,
    pub(super) effective_object_identity: ObjectIdentity,
    pub(super) title: String,
}

pub(super) struct PickerTargetInputs<'frame> {
    pub(super) snapshot: Option<OverrideEditTarget>,
    pub(super) tokens: &'frame OverrideTokens,
    pub(super) object_identity: ObjectIdentity,
    pub(super) upgrade_unit_identity: Option<ObjectIdentity>,
}

impl From<PickerTargetInputs<'_>> for PickerTarget {
    fn from(inputs: PickerTargetInputs<'_>) -> Self {
        let PickerTargetInputs {
            snapshot,
            tokens,
            object_identity,
            upgrade_unit_identity,
        } = inputs;
        let open_state = snapshot.is_some();
        let is_research_context = matches!(snapshot, Some(OverrideEditTarget::ResearchHotkey));
        let current_token = match snapshot {
            Some(OverrideEditTarget::Hotkey) => tokens.hotkey,
            Some(OverrideEditTarget::ResearchHotkey) => tokens.research,
            Some(OverrideEditTarget::AlternativeHotkey) => tokens.alternative,
            Some(OverrideEditTarget::UpgradeHotkey) => tokens.upgrade,
            None => None,
        };
        let upgrade_state = matches!(snapshot, Some(OverrideEditTarget::UpgradeHotkey));
        let effective_object_identity = if upgrade_state {
            upgrade_unit_identity.unwrap_or(object_identity)
        } else {
            object_identity
        };
        let title = match snapshot {
            Some(OverrideEditTarget::ResearchHotkey) => String::from("Pick a research hotkey"),
            _ => String::from("Pick a hotkey"),
        };
        Self {
            open_state,
            is_research_context,
            current_token,
            effective_object_identity,
            title,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct PickerContext {
    pub(super) layout: GridLayout,
    pub(super) container_slots: Rc<[SlotIdentity]>,
    pub(super) target_object_identity: ObjectIdentity,
    pub(super) current_token: Option<HotkeyToken>,
    pub(super) is_research_context: bool,
}

#[derive(Clone, PartialEq)]
pub(super) struct PickerBoard {
    pub(super) rows: Vec<Vec<KeyPickerCell>>,
}

impl PickerBoard {
    pub(super) fn compose(
        game_reference: &GameReference,
        context: &PickerContext,
        custom_keys: &CustomKeys,
    ) -> Self {
        let container = &context.container_slots;
        let layout = context.layout;
        let is_research_context = context.is_research_context;
        let target = context.target_object_identity;
        let rows = compose_picker_rows()
            .iter()
            .map(|row| {
                row.iter()
                    .map(|token| {
                        let token_value = *token;
                        let state = if Some(token_value) == context.current_token {
                            KeyPickerCellState::CurrentKey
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
                            KeyPickerCellState::Availability
                        };
                        KeyPickerCell::from((token_value, state))
                    })
                    .collect()
            })
            .collect();
        Self { rows }
    }

    pub(super) fn rows(self) -> Vec<Vec<KeyPickerCell>> {
        self.rows
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct OverridePickerSlots {
    pub(super) slots: Rc<[SlotIdentity]>,
}

impl OverridePickerSlots {
    pub(super) fn alternative(object_identity: ObjectIdentity, container: &[SlotIdentity]) -> Self {
        let mut slot_identities: Vec<SlotIdentity> = Vec::with_capacity(container.len() + 1);
        let off_state_slot = SlotIdentity::OffState {
            ability_identity: AbilityIdentity::from(object_identity),
        };
        slot_identities.push(off_state_slot);
        for slot in container.iter() {
            if let SlotIdentity::Ability { ability_identity } = slot
                && ability_identity.object_identity() == object_identity
            {
                continue;
            }
            slot_identities.push(*slot);
        }
        let slots = Rc::from(slot_identities);
        Self { slots }
    }

    pub(super) fn compose_upgrade_slots(
        upgrade_identity: ObjectIdentity,
        base_object_identity: ObjectIdentity,
        container: &[SlotIdentity],
    ) -> Self {
        let mut slot_identities: Vec<SlotIdentity> = Vec::with_capacity(container.len() + 1);
        let upgrade_slot = SlotIdentity::Ability {
            ability_identity: AbilityIdentity::from(upgrade_identity),
        };
        slot_identities.push(upgrade_slot);
        for slot in container.iter() {
            if let SlotIdentity::Ability { ability_identity } = slot
                && ability_identity.object_identity() == base_object_identity
            {
                continue;
            }
            slot_identities.push(*slot);
        }
        let slots = Rc::from(slot_identities);
        Self { slots }
    }

    pub(super) fn slots(self) -> Rc<[SlotIdentity]> {
        self.slots
    }
}

const LETTER_ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

fn compose_picker_rows() -> Vec<Vec<HotkeyToken>> {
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

fn use_override_edit(
    props: &HotkeyOverrideModel,
    visibility: &FieldVisibility,
    tokens: &OverrideTokens,
) -> OverrideEdit {
    let detail = props.detail.clone();
    let editor = use_editor_state();
    let custom_keys_service = use_custom_keys_service();
    let mut editing_target = use_signal::<Option<OverrideEditTarget>>(|| None);
    let mut hotkey_assign_request = editor.hotkey_assign_request();
    let hotkey_field_availability = visibility.hotkey_field_visibility;
    let research_field_availability = visibility.research_field_visibility;
    use_effect(move || {
        if !*hotkey_assign_request.read() {
            return;
        }
        let hotkey_target = hotkey_field_availability.then_some(OverrideEditTarget::Hotkey);
        let research_target = research_field_availability
            .then_some(OverrideEditTarget::ResearchHotkey);
        editing_target.set(hotkey_target.or(research_target));
        hotkey_assign_request.set(false);
    });

    let snapshot = *editing_target.read();
    let object_identity = detail.object_identity();
    let upgrade_unit_identity = detail
        .maybe_replacement()
        .map(|replacement| replacement.unit());
    let off_state = detail.has_off_slot();
    let command_state = detail.has_command();
    let picker_inputs = PickerTargetInputs {
        snapshot,
        tokens,
        object_identity,
        upgrade_unit_identity,
    };
    let picker = PickerTarget::from(picker_inputs);

    let hotkey_activate_handler = EventHandler::new(move |_: ()| {
        editing_target.set(Some(OverrideEditTarget::Hotkey))
    });
    let research_activate_handler = EventHandler::new(move |_: ()| {
        editing_target.set(Some(OverrideEditTarget::ResearchHotkey))
    });
    let alternative_activation_handler = EventHandler::new(move |_: ()| {
        editing_target.set(Some(OverrideEditTarget::AlternativeHotkey))
    });
    let upgrade_activate_handler = EventHandler::new(move |_: ()| {
        editing_target.set(Some(OverrideEditTarget::UpgradeHotkey))
    });
    let close_handler = EventHandler::new(move |_: ()| editing_target.set(None));

    let picker_object_identity = picker.effective_object_identity;
    let pick_handler = EventHandler::new(move |token: HotkeyToken| {
        let active_target = *editing_target.read();
        let active_target = active_target.expect("an open picker has a target");
        let picker_ability = AbilityIdentity::from(picker_object_identity);
        let hotkey_target = match active_target {
            OverrideEditTarget::Hotkey if off_state => {
                HotkeyTarget::from((picker_ability, ButtonRole::OffButton))
            }
            OverrideEditTarget::Hotkey if command_state => {
                HotkeyTarget::from(picker_object_identity)
            }
            OverrideEditTarget::Hotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::OnButton))
            }
            OverrideEditTarget::ResearchHotkey => {
                HotkeyTarget::from((picker_ability, ButtonRole::ResearchButton))
            }
            OverrideEditTarget::AlternativeHotkey => {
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

    OverrideEdit {
        snapshot,
        picker,
        hotkey_activate_handler,
        research_activate_handler,
        alternative_activation_handler,
        upgrade_activate_handler,
        pick_handler,
        close_handler,
    }
}

fn use_position_pickers() -> PositionPickers {
    let alternative_open_state = use_signal::<bool>(|| false);
    let upgrade_open_state = use_signal::<bool>(|| false);
    let mut alternative_click_state = alternative_open_state;
    let hotkey_alternative_position_click_handler = EventHandler::new(move |_: ()| {
        alternative_click_state.set(true)
    });
    let mut upgrade_click_state = upgrade_open_state;
    let hotkey_upgrade_position_click_handler = EventHandler::new(move |_: ()| {
        upgrade_click_state.set(true)
    });
    PositionPickers {
        alternative_open_state,
        upgrade_open_state,
        hotkey_alternative_position_click_handler,
        hotkey_upgrade_position_click_handler,
    }
}

pub(super) fn use_hotkey_override(props: &HotkeyOverrideModel) -> HotkeyOverridePresentation {
    let detail = props.detail.clone();
    let custom_keys_service = use_custom_keys_service();
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let editor = use_editor_state();
    let tier_overrides = editor.tier_overrides();
    let is_research_context = *editor.research_selection().read();
    let layout_snapshot = *grid_layout.read();
    let object_identity = detail.object_identity();
    let upgrade_unit_identity = detail
        .maybe_replacement()
        .map(|replacement| replacement.unit());

    let tokens_inputs = OverrideTokensInputs {
        detail: &detail,
        layout: layout_snapshot,
    };
    let tokens = OverrideTokens::from(tokens_inputs);
    let alternative_content = AlternativeContent::from(&detail);
    let visibility_inputs = FieldVisibilityInputs {
        detail: &detail,
        is_research_context,
        alternative_content: &alternative_content,
    };
    let visibility = FieldVisibility::from(visibility_inputs);
    let stored_tier_index = tier_overrides.read().tier_index(object_identity);
    let tier_inputs = TierResolutionInputs {
        detail: &detail,
        stored_tier_index,
    };
    let tiers = TierResolution::from(tier_inputs);
    let step_inputs = TierStepInputs {
        object_identity,
        total_tier_count: tiers.total_tier_count,
        tier_overrides,
    };
    let tier_navigation = TierStep::from(step_inputs);

    let override_edit = use_override_edit(props, &visibility, &tokens);
    let pickers = use_position_pickers();

    let hotkey_edit_state = override_edit.snapshot == Some(OverrideEditTarget::Hotkey);
    let research_edit_state = override_edit.snapshot == Some(OverrideEditTarget::ResearchHotkey);
    let alternative_edit_state = override_edit.snapshot
        == Some(OverrideEditTarget::AlternativeHotkey);
    let upgrade_edit_state = override_edit.snapshot == Some(OverrideEditTarget::UpgradeHotkey);
    let hotkey_view = HotkeyFieldView::from((tokens.hotkey, hotkey_edit_state));
    let research_view = HotkeyFieldView::from((tokens.research, research_edit_state));
    let alternative_view = HotkeyFieldView::from((tokens.alternative, alternative_edit_state));
    let upgrade_view = HotkeyFieldView::from((tokens.upgrade, upgrade_edit_state));

    let picker_rows = if override_edit.picker.open_state {
        let container_slots = props.active_container_slots.clone();
        let picker_context = PickerContext {
            layout: layout_snapshot,
            container_slots,
            target_object_identity: override_edit.picker.effective_object_identity,
            current_token: override_edit.picker.current_token,
            is_research_context: override_edit.picker.is_research_context,
        };
        let read_guard = loaded_keys.read();
        let board = PickerBoard::compose(
            &custom_keys_service.game_reference(),
            &picker_context,
            &read_guard,
        );
        board.rows()
    } else {
        Vec::new()
    };

    let alternative_picker_visibility = *pickers.alternative_open_state.read();
    let upgrade_picker_visibility = *pickers.upgrade_open_state.read();
    let alternative_display_name = detail
        .maybe_off_state()
        .and_then(|off_state| off_state.maybe_name())
        .map(str::to_owned)
        .unwrap_or_else(|| detail.name().to_string());
    let upgrade_display_name = detail
        .maybe_replacement()
        .and_then(|replacement| replacement.maybe_name())
        .map(str::to_owned)
        .unwrap_or_else(|| String::from("Upgraded form"));
    let alternative_picker_slots = if alternative_picker_visibility {
        let picker_slots = OverridePickerSlots::alternative(
            object_identity,
            &props.active_container_slots,
        );
        picker_slots.slots()
    } else {
        OverridePickerSlots::default().slots()
    };
    let upgrade_picker_slots = match (upgrade_picker_visibility, upgrade_unit_identity) {
        (true, Some(upgrade_identity)) => {
            let picker_slots = OverridePickerSlots::compose_upgrade_slots(
                upgrade_identity,
                object_identity,
                &props.active_container_slots,
            );
            picker_slots.slots()
        }
        _ => OverridePickerSlots::default().slots(),
    };

    let inputs = HotkeyOverrideInputs {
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
    };
    HotkeyOverridePresentation::from(inputs)
}
