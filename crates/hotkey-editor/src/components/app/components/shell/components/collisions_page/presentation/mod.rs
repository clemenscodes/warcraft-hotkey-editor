mod breadcrumbs;

pub(crate) use breadcrumbs::CollisionBreadcrumbsInputs;

use super::components::body::ContentModel;
use super::model::CollisionsPageModel;
use super::model::{
    CollisionEntry, CollisionList, HotkeysContent, PositionsContent, UnitPositionsContent,
};
use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use crate::components::app::components::shell::components::icons::ResolvedIcon;
use crate::services::collision_selection::CollisionSelection;
use crate::services::collision_selection::context::use_collision_selection;
use crate::services::customkeys::context::use_custom_keys_service;
use crate::services::customkeys::context::use_loaded_keys;
use crate::services::grid_layout::context::use_grid_layout;
use crate::services::navigation::app_view::{AppView, CollisionKind};
use crate::services::navigation::context::use_view_navigation;
use crate::services::navigation::view_navigation::ViewNavigationContext;
use dioxus::prelude::{Memo, ReadableExt, Signal, WritableExt, use_effect, use_memo, use_reactive};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use keybind_core_collision::cross_unit_report::{
    CrossUnitCollisionReport, PositionGroup, SharedSlot,
};
use keybind_core_collision::unit_report::{UnitCollisionReport, UnitCollisions};
use keybind_core_command_card::SlotName;
use keybind_core_slot::SlotIdentity;
use std::collections::{HashMap, HashSet};
use warcraft_core_catalog::Catalog;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct AbilityIconView {
    object_id: ObjectIdentity,
    icon_url: Option<String>,
    name: String,
}

impl From<(&Catalog, SlotIdentity)> for AbilityIconView {
    fn from((catalog, slot_id): (&Catalog, SlotIdentity)) -> Self {
        let resolution = AbilityResolution::from((catalog, slot_id));
        let object_id = slot_id.object_identity();
        Self {
            object_id,
            icon_url: resolution.icon_url,
            name: resolution.name,
        }
    }
}

impl AbilityIconView {
    pub fn object_id(&self) -> ObjectIdentity {
        self.object_id
    }

    pub fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, PartialEq)]
pub struct UnitIconView {
    unit_id: ObjectIdentity,
    name: String,
    icon_url: Option<String>,
}

impl From<(&Catalog, ObjectIdentity)> for UnitIconView {
    fn from((catalog, unit_id): (&Catalog, ObjectIdentity)) -> Self {
        let icon = ResolvedIcon::from((catalog, unit_id));
        let icon_url = icon.icon_url().map(str::to_owned);
        let name = icon.name_or(unit_id);
        Self {
            unit_id,
            name,
            icon_url,
        }
    }
}

impl UnitIconView {
    pub fn unit_id(&self) -> ObjectIdentity {
        self.unit_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }
}

#[derive(Clone, PartialEq)]
pub struct RivalAbilityView {
    ability: AbilityIconView,
    carrier_unit_ids: Vec<ObjectIdentity>,
    carrier_count: usize,
}

impl RivalAbilityView {
    pub fn ability(&self) -> &AbilityIconView {
        &self.ability
    }

    pub fn carrier_unit_ids(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_ids
    }

    pub fn extra_count(&self) -> usize {
        self.carrier_count.saturating_sub(1)
    }
}

#[derive(Clone, PartialEq)]
pub struct ConflictView {
    unit: UnitIconView,
    own_ability: RivalAbilityView,
    shared_ability: RivalAbilityView,
}

impl ConflictView {
    pub fn unit(&self) -> &UnitIconView {
        &self.unit
    }

    pub fn own_ability(&self) -> &RivalAbilityView {
        &self.own_ability
    }

    pub fn shared_ability(&self) -> &RivalAbilityView {
        &self.shared_ability
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct AbilityPairKey {
    mover_object_id: ObjectIdentity,
    anchor_object_id: ObjectIdentity,
}

#[derive(Clone, PartialEq)]
pub struct IslandView {
    key: String,
    coordinate: Coordinate,
    conflicts: Vec<ConflictView>,
    collision_count: usize,
}

impl From<(&Catalog, &PositionGroup)> for IslandView {
    fn from((catalog, group): (&Catalog, &PositionGroup)) -> Self {
        let coordinate = group.coordinate();
        let key_column = u8::from(coordinate.column());
        let key_row = u8::from(coordinate.row());
        let shared_entries = group.shared_slots();
        let mut shared_map: HashMap<&'static str, &SharedSlot> =
            HashMap::with_capacity(shared_entries.len());
        for partner in shared_entries {
            let slot_key = partner.slot_identity().text();
            shared_map.insert(slot_key, partner);
        }
        let affected_entries = group.affected_units();
        let mut conflicts: Vec<ConflictView> = Vec::with_capacity(affected_entries.len());
        for affected_entry in affected_entries {
            let colliding_slots = affected_entry.colliding_slots().iter();
            let colliding_slot_ids: Vec<SlotIdentity> = colliding_slots
                .map(|colliding_slot| colliding_slot.slot_identity())
                .collect();
            let mut shared_slot_option: Option<SlotIdentity> = None;
            let mut shared_entry_option: Option<&SharedSlot> = None;
            for slot_id in &colliding_slot_ids {
                let slot_key = slot_id.text();
                let Some(candidate) = shared_map.get(slot_key).copied() else {
                    continue;
                };
                let candidate_count = candidate.unit_identities().len();
                let is_better = match shared_entry_option {
                    Some(current) => candidate_count > current.unit_identities().len(),
                    None => true,
                };
                if is_better {
                    shared_slot_option = Some(*slot_id);
                    shared_entry_option = Some(candidate);
                }
            }
            let Some(shared_slot) = shared_slot_option else {
                continue;
            };
            let Some(shared_entry) = shared_entry_option else {
                continue;
            };
            let own_slot = colliding_slot_ids
                .iter()
                .copied()
                .find(|slot_id| *slot_id != shared_slot)
                .unwrap_or(shared_slot);
            let own_ability_icon = AbilityIconView::from((catalog, own_slot));
            let shared_ability_icon = AbilityIconView::from((catalog, shared_slot));
            let affected_unit_object_id = affected_entry.unit_identity();
            let affected_unit = UnitIconView::from((catalog, affected_unit_object_id));
            let mut shared_carrier_unit_ids: Vec<ObjectIdentity> =
                Vec::with_capacity(shared_entry.unit_identities().len());
            for carrier_object in shared_entry.unit_identities() {
                let carrier_value = *carrier_object;
                shared_carrier_unit_ids.push(carrier_value);
            }
            let shared_carrier_count = shared_entry.unit_identities().len();
            let shared_ability = RivalAbilityView {
                ability: shared_ability_icon,
                carrier_unit_ids: shared_carrier_unit_ids,
                carrier_count: shared_carrier_count,
            };
            let own_slot_key = own_slot.text();
            let own_shared_entry_option = shared_map.get(own_slot_key).copied();
            let own_carrier_unit_ids: Vec<ObjectIdentity> = match own_shared_entry_option {
                Some(entry) => entry.unit_identities().to_vec(),
                None => {
                    let single = affected_unit_object_id;
                    vec![single]
                }
            };
            let own_carrier_count = match own_shared_entry_option {
                Some(entry) => entry.unit_identities().len(),
                None => 1,
            };
            let own_ability = RivalAbilityView {
                ability: own_ability_icon,
                carrier_unit_ids: own_carrier_unit_ids,
                carrier_count: own_carrier_count,
            };
            let conflict = ConflictView {
                unit: affected_unit,
                own_ability,
                shared_ability,
            };
            conflicts.push(conflict);
        }
        conflicts.sort_by_key(|conflict| {
            let mover_carrier_count = conflict.own_ability.carrier_count;
            let anchor_carrier_count = conflict.shared_ability.carrier_count;
            let combined_carrier_weight = mover_carrier_count + anchor_carrier_count;
            std::cmp::Reverse(combined_carrier_weight)
        });
        let mut seen_ability_pairs: HashSet<AbilityPairKey> = HashSet::new();
        conflicts.retain(|conflict| {
            let mover_object_id = conflict.own_ability.ability.object_id;
            let anchor_object_id = conflict.shared_ability.ability.object_id;
            let pair_key = AbilityPairKey {
                mover_object_id,
                anchor_object_id,
            };
            seen_ability_pairs.insert(pair_key)
        });
        let collision_count = conflicts.len();
        let first_shared_str = shared_entries
            .first()
            .map(|partner| partner.slot_identity().text())
            .unwrap_or("");
        let key = format!("{key_column}:{key_row}:{first_shared_str}");
        Self {
            key,
            coordinate,
            conflicts,
            collision_count,
        }
    }
}

impl IslandView {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn conflicts(&self) -> &[ConflictView] {
        &self.conflicts
    }

    pub fn collision_count(&self) -> usize {
        self.collision_count
    }
}

struct AbilityResolution {
    icon_url: Option<String>,
    name: String,
}

impl From<(&Catalog, SlotIdentity)> for AbilityResolution {
    fn from((catalog, slot_id): (&Catalog, SlotIdentity)) -> Self {
        let icon = ResolvedIcon::from((catalog, slot_id.object_identity()));
        let icon_url = icon.icon_url().map(str::to_owned);
        let name = match icon.name() {
            Some(name) => name.to_owned(),
            None => String::from(SlotName::from((catalog, slot_id)).text()),
        };
        Self { icon_url, name }
    }
}

impl From<(&Catalog, &CrossUnitCollisionReport)> for CollisionList<IslandView> {
    fn from((catalog, report): (&Catalog, &CrossUnitCollisionReport)) -> Self {
        let groups = report.position_groups();
        let mut islands: Vec<IslandView> = Vec::with_capacity(groups.len());
        for group in groups {
            let island = IslandView::from((catalog, group));
            islands.push(island);
        }
        islands.sort_by_key(|island| std::cmp::Reverse(island.collision_count));
        Self::from(islands)
    }
}

#[derive(Clone, PartialEq)]
pub struct HotkeyConflictView {
    hotkey_label: String,
    role_label: String,
    abilities: Vec<AbilityIconView>,
}

impl HotkeyConflictView {
    pub fn hotkey_label(&self) -> &str {
        &self.hotkey_label
    }

    pub fn role_label(&self) -> &str {
        &self.role_label
    }

    pub fn abilities(&self) -> &[AbilityIconView] {
        &self.abilities
    }
}

#[derive(Clone, PartialEq)]
pub struct CollisionUnitView<Conflict> {
    key: String,
    unit: UnitIconView,
    collision_count: usize,
    conflicts: Vec<Conflict>,
}

impl<Conflict> CollisionUnitView<Conflict> {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn unit(&self) -> &UnitIconView {
        &self.unit
    }

    pub fn collision_count(&self) -> usize {
        self.collision_count
    }

    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }
}

pub type HotkeyUnitView = CollisionUnitView<HotkeyConflictView>;

pub type UnitPositionUnitView = CollisionUnitView<UnitPositionConflictView>;

#[derive(Clone, PartialEq)]
struct HotkeyConflicts {
    conflicts: Vec<HotkeyConflictView>,
}

impl From<(&Catalog, &UnitCollisions)> for HotkeyConflicts {
    fn from((catalog, entry): (&Catalog, &UnitCollisions)) -> Self {
        let collisions = entry.hotkey_collisions().iter();
        let mut conflicts: Vec<HotkeyConflictView> = collisions
            .map(|collision| {
                let slot_identities = collision.slot_identities().iter();
                let abilities =
                    slot_identities.map(|slot_id| AbilityIconView::from((catalog, *slot_id)));
                HotkeyConflictView {
                    hotkey_label: collision.letter().to_string(),
                    role_label: collision.grid_role().to_string(),
                    abilities: abilities.collect(),
                }
            })
            .collect();
        conflicts.sort_by_key(|conflict| std::cmp::Reverse(conflict.abilities.len()));
        Self { conflicts }
    }
}

impl From<(&Catalog, &UnitCollisionReport)> for CollisionList<HotkeyUnitView> {
    fn from((catalog, report): (&Catalog, &UnitCollisionReport)) -> Self {
        let entries = report.units();
        let mut units: Vec<HotkeyUnitView> = Vec::with_capacity(entries.len());
        for entry in entries {
            let hotkey_conflicts = HotkeyConflicts::from((catalog, entry));
            let conflicts = hotkey_conflicts.conflicts;
            if conflicts.is_empty() {
                continue;
            }
            let collision_count = conflicts.len();
            let unit_object_id = entry.unit_identity();
            let unit_id_value = unit_object_id.text();
            let unit = UnitIconView::from((catalog, unit_object_id));
            let key = unit_id_value.to_owned();
            let unit_view = HotkeyUnitView {
                key,
                unit,
                collision_count,
                conflicts,
            };
            units.push(unit_view);
        }
        units.sort_by_key(|unit_view| std::cmp::Reverse(unit_view.collision_count));
        Self::from(units)
    }
}

#[derive(Clone, PartialEq)]
pub struct UnitPositionConflictView {
    coordinate: Coordinate,
    role_label: String,
    abilities: Vec<AbilityIconView>,
}

impl UnitPositionConflictView {
    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn role_label(&self) -> &str {
        &self.role_label
    }

    pub fn abilities(&self) -> &[AbilityIconView] {
        &self.abilities
    }
}

#[derive(Clone, PartialEq)]
struct UnitPositionConflicts {
    conflicts: Vec<UnitPositionConflictView>,
}

impl From<(&Catalog, &UnitCollisions)> for UnitPositionConflicts {
    fn from((catalog, entry): (&Catalog, &UnitCollisions)) -> Self {
        let collisions = entry.position_collisions().iter();
        let mut conflicts: Vec<UnitPositionConflictView> = collisions
            .map(|collision| {
                let slot_identities = collision.slot_identities().iter();
                let abilities =
                    slot_identities.map(|slot_id| AbilityIconView::from((catalog, *slot_id)));
                UnitPositionConflictView {
                    coordinate: collision.coordinate(),
                    role_label: collision.grid_role().to_string(),
                    abilities: abilities.collect(),
                }
            })
            .collect();
        conflicts.sort_by_key(|conflict| std::cmp::Reverse(conflict.abilities.len()));
        Self { conflicts }
    }
}

impl From<(&Catalog, &UnitCollisionReport)> for CollisionList<UnitPositionUnitView> {
    fn from((catalog, report): (&Catalog, &UnitCollisionReport)) -> Self {
        let entries = report.units();
        let mut units: Vec<UnitPositionUnitView> = Vec::with_capacity(entries.len());
        for entry in entries {
            let position_conflicts = UnitPositionConflicts::from((catalog, entry));
            let conflicts = position_conflicts.conflicts;
            if conflicts.is_empty() {
                continue;
            }
            let collision_count = conflicts.len();
            let unit_object_id = entry.unit_identity();
            let unit_id_value = unit_object_id.text();
            let unit = UnitIconView::from((catalog, unit_object_id));
            let key = unit_id_value.to_owned();
            let unit_view = UnitPositionUnitView {
                key,
                unit,
                collision_count,
                conflicts,
            };
            units.push(unit_view);
        }
        units.sort_by_key(|unit_view| std::cmp::Reverse(unit_view.collision_count));
        Self::from(units)
    }
}

pub(super) struct CollisionsPagePresentation {
    pub(super) breadcrumbs: Vec<BreadcrumbView>,
    pub(super) content: ContentModel,
}

fn use_route_reconcile(
    kind: CollisionKind,
    entry: Option<String>,
    view_navigation: ViewNavigationContext,
    selection: CollisionSelection,
) {
    use_effect(use_reactive!(|(kind, entry)| {
        let view = AppView::Collisions { kind };
        view_navigation.restore_view(view);
        let mut selection = match kind {
            CollisionKind::Positions => selection.selected_island(),
            CollisionKind::Hotkeys => selection.selected_hotkey_unit(),
            CollisionKind::UnitPositions => selection.selected_unit_position(),
        };
        if *selection.peek() != entry {
            selection.set(entry.clone());
        }
    }));
}

fn use_valid_selection<View>(memo: Memo<CollisionList<View>>, selection: Signal<Option<String>>)
where
    View: CollisionEntry + PartialEq + 'static,
{
    let mut selection = selection;
    use_effect(move || {
        let list = memo.read();
        let views = &list.views;
        if views.is_empty() {
            return;
        }
        let current = selection.read().clone();
        let still_valid = match current {
            Some(ref key) => views.iter().any(|view| view.key() == key),
            None => false,
        };
        if !still_valid {
            let first_key = views.first().map(|view| view.key().to_owned());
            if let Some(key) = first_key {
                selection.set(Some(key));
            }
        }
    });
}

pub(super) fn use_collisions_page(props: &CollisionsPageModel) -> CollisionsPagePresentation {
    let view_navigation = use_view_navigation();
    let selection = use_collision_selection();
    let custom_keys_service = use_custom_keys_service();
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let kind = CollisionKind::from_query_param(props.kind.as_deref());
    let entry = props.entry.clone().filter(|value| !value.is_empty());
    use_route_reconcile(kind, entry, view_navigation, selection);

    let islands_memo = use_memo(move || {
        let report = custom_keys_service.cross_unit_collisions();
        CollisionList::<IslandView>::from((custom_keys_service.game_reference().catalog(), &report))
    });
    let hotkey_units_memo = use_memo(move || {
        let layout = *grid_layout.read();
        let report = custom_keys_service.unit_collisions(layout);
        CollisionList::<HotkeyUnitView>::from((
            custom_keys_service.game_reference().catalog(),
            &report,
        ))
    });
    let unit_positions_memo = use_memo(move || {
        let layout = *grid_layout.read();
        let report = custom_keys_service.unit_collisions(layout);
        CollisionList::<UnitPositionUnitView>::from((
            custom_keys_service.game_reference().catalog(),
            &report,
        ))
    });

    let selected_island = selection.selected_island();
    let selected_hotkey_unit = selection.selected_hotkey_unit();
    let selected_unit_position = selection.selected_unit_position();
    use_valid_selection(islands_memo, selected_island);
    use_valid_selection(hotkey_units_memo, selected_hotkey_unit);
    use_valid_selection(unit_positions_memo, selected_unit_position);

    let islands = islands_memo();
    let hotkey_units = hotkey_units_memo();
    let unit_positions = unit_positions_memo();
    let has_file = loaded_keys.read().is_some();

    let breadcrumb_inputs = CollisionBreadcrumbsInputs {
        active_kind: kind,
        position_count: islands.unit_count,
        unit_position_count: unit_positions.collision_count,
        hotkey_count: hotkey_units.collision_count,
        view_navigation,
    };
    let breadcrumbs: Vec<BreadcrumbView> = breadcrumb_inputs.into();
    let content = match kind {
        CollisionKind::Hotkeys => {
            let inputs = HotkeysContent {
                has_file,
                list: hotkey_units,
            };
            ContentModel::from(inputs)
        }
        CollisionKind::UnitPositions => {
            let inputs = UnitPositionsContent {
                has_file,
                list: unit_positions,
            };
            ContentModel::from(inputs)
        }
        CollisionKind::Positions => {
            let inputs = PositionsContent {
                has_file,
                list: islands,
            };
            ContentModel::from(inputs)
        }
    };
    CollisionsPagePresentation {
        breadcrumbs,
        content,
    }
}

impl Layer for CollisionsPagePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CollisionsPagePresentation {
    type Model = CollisionsPageModel;
}
