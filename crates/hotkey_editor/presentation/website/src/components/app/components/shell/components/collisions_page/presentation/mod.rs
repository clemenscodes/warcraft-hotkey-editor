mod breadcrumbs;

pub(crate) use breadcrumbs::CollisionBreadcrumbsInputs;

use super::components::body::ContentModel;
use super::model::CollisionsPageModel;
use super::model::{
    CollisionEntry, CollisionList, HotkeysContent, PositionsContent, UnitPositionsContent,
};
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::icons::ResolvedIcon;
use crate::services::collision_selection::CollisionSelection;
use crate::services::collision_selection::context::use_collision_selection;
use crate::services::custom_keys::context::use_custom_keys_service;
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
    object_identity: ObjectIdentity,
    icon_address: Option<String>,
    name: String,
}

impl From<(&Catalog, SlotIdentity)> for AbilityIconView {
    fn from((catalog, slot_identity): (&Catalog, SlotIdentity)) -> Self {
        let resolution = AbilityResolution::from((catalog, slot_identity));
        let object_identity = slot_identity.object_identity();
        Self {
            object_identity,
            icon_address: resolution.icon_address,
            name: resolution.name,
        }
    }
}

impl AbilityIconView {
    pub fn object_identity(&self) -> ObjectIdentity {
        self.object_identity
    }

    pub fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, PartialEq)]
pub struct UnitIconView {
    unit_identity: ObjectIdentity,
    name: String,
    icon_address: Option<String>,
}

impl From<(&Catalog, ObjectIdentity)> for UnitIconView {
    fn from((catalog, unit_identity): (&Catalog, ObjectIdentity)) -> Self {
        let icon = ResolvedIcon::from((catalog, unit_identity));
        let icon_address = icon.icon_address().map(str::to_owned);
        let name = icon.resolve_name(unit_identity);
        Self {
            unit_identity,
            name,
            icon_address,
        }
    }
}

impl UnitIconView {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }
}

#[derive(Clone, PartialEq)]
pub struct RivalAbilityView {
    ability: AbilityIconView,
    carrier_unit_identities: Vec<ObjectIdentity>,
    carrier_count: usize,
}

impl RivalAbilityView {
    pub fn ability(&self) -> &AbilityIconView {
        &self.ability
    }

    pub fn carrier_unit_identities(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_identities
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
    mover_object_identity: ObjectIdentity,
    anchor_object_identity: ObjectIdentity,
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
        let mut shared_map: HashMap<&'static str, &SharedSlot> = HashMap::with_capacity(
            shared_entries.len(),
        );
        for partner in shared_entries {
            let slot_key = partner.slot_identity().text();
            shared_map.insert(slot_key, partner);
        }
        let affected_entries = group.affected_units();
        let mut conflicts: Vec<ConflictView> = Vec::with_capacity(affected_entries.len());
        for affected_entry in affected_entries {
            let colliding_slots = affected_entry.colliding_slots().iter();
            let colliding_slot_identities: Vec<SlotIdentity> = colliding_slots
                .map(|colliding_slot| colliding_slot.slot_identity())
                .collect();
            let shared_slots = colliding_slot_identities
                .iter()
                .rev()
                .filter_map(|slot_identity| {
                    let shared_entry = shared_map.get(slot_identity.text()).copied();
                    shared_entry.map(|shared_entry| (*slot_identity, shared_entry))
                });
            let (shared_slot, shared_entry) = shared_slots
                .max_by_key(|(_, shared_entry)| shared_entry.unit_identities().len())
                .expect("a unit of a collision has a shared slot");
            let own_slot = colliding_slot_identities
                .iter()
                .copied()
                .find(|slot_identity| *slot_identity != shared_slot)
                .unwrap_or(shared_slot);
            let own_ability_icon = AbilityIconView::from((catalog, own_slot));
            let shared_ability_icon = AbilityIconView::from((catalog, shared_slot));
            let affected_unit_object_identity = affected_entry.unit_identity();
            let affected_unit = UnitIconView::from((catalog, affected_unit_object_identity));
            let mut shared_carrier_unit_identities: Vec<ObjectIdentity> = Vec::with_capacity(
                shared_entry.unit_identities().len(),
            );
            for carrier_object in shared_entry.unit_identities() {
                let carrier_value = *carrier_object;
                shared_carrier_unit_identities.push(carrier_value);
            }
            let shared_carrier_count = shared_entry.unit_identities().len();
            let shared_ability = RivalAbilityView {
                ability: shared_ability_icon,
                carrier_unit_identities: shared_carrier_unit_identities,
                carrier_count: shared_carrier_count,
            };
            let own_slot_key = own_slot.text();
            let own_shared_entry_option = shared_map.get(own_slot_key).copied();
            let own_carrier_unit_identities: Vec<ObjectIdentity> = match own_shared_entry_option {
                Some(entry) => entry.unit_identities().to_vec(),
                None => {
                    let affected_unit = affected_unit_object_identity;
                    vec![affected_unit]
                }
            };
            let own_carrier_count = match own_shared_entry_option {
                Some(entry) => entry.unit_identities().len(),
                None => 1,
            };
            let own_ability = RivalAbilityView {
                ability: own_ability_icon,
                carrier_unit_identities: own_carrier_unit_identities,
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
            let mover_object_identity = conflict.own_ability.ability.object_identity;
            let anchor_object_identity = conflict.shared_ability.ability.object_identity;
            let pair_key = AbilityPairKey {
                mover_object_identity,
                anchor_object_identity,
            };
            seen_ability_pairs.insert(pair_key)
        });
        let collision_count = conflicts.len();
        let first_shared_text = shared_entries
            .first()
            .map(|partner| partner.slot_identity().text())
            .unwrap_or("");
        let key = format!("{key_column}:{key_row}:{first_shared_text}");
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
    icon_address: Option<String>,
    name: String,
}

impl From<(&Catalog, SlotIdentity)> for AbilityResolution {
    fn from((catalog, slot_identity): (&Catalog, SlotIdentity)) -> Self {
        let icon = ResolvedIcon::from((catalog, slot_identity.object_identity()));
        let icon_address = icon.icon_address().map(str::to_owned);
        let name = match icon.name() {
            Some(name) => name.to_owned(),
            None => String::from(SlotName::from((catalog, slot_identity)).text()),
        };
        Self { icon_address, name }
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
                let abilities = slot_identities
                    .map(|slot_identity| AbilityIconView::from((catalog, *slot_identity)));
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
            let unit_object_identity = entry.unit_identity();
            let unit_identity_value = unit_object_identity.text();
            let unit = UnitIconView::from((catalog, unit_object_identity));
            let key = unit_identity_value.to_owned();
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
                let abilities = slot_identities
                    .map(|slot_identity| AbilityIconView::from((catalog, *slot_identity)));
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
            let unit_object_identity = entry.unit_identity();
            let unit_identity_value = unit_object_identity.text();
            let unit = UnitIconView::from((catalog, unit_object_identity));
            let key = unit_identity_value.to_owned();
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
    pub(super) breadcrumbs: Vec<Breadcrumb>,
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
        let selected_key = selection.read().clone();
        let views = &list.views;
        let validity = views
            .iter()
            .any(|view| Some(view.key()) == selected_key.as_deref());
        if !validity && let Some(view) = views.first() {
            selection.set(Some(view.key().to_owned()));
        }
    });
}

pub(super) fn use_collisions_page(props: &CollisionsPageModel) -> CollisionsPagePresentation {
    let view_navigation = use_view_navigation();
    let selection = use_collision_selection();
    let custom_keys_service = use_custom_keys_service();
    let grid_layout = use_grid_layout();
    let kind = CollisionKind::parse_query_parameter(props.kind.as_deref());
    let entry = props.entry.clone().filter(|value| !value.is_empty());
    use_route_reconcile(kind, entry, view_navigation, selection);

    let island_memo = use_memo(move || {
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
    use_valid_selection(island_memo, selected_island);
    use_valid_selection(hotkey_units_memo, selected_hotkey_unit);
    use_valid_selection(unit_positions_memo, selected_unit_position);

    let islands = island_memo();
    let hotkey_units = hotkey_units_memo();
    let unit_positions = unit_positions_memo();

    let breadcrumb_inputs = CollisionBreadcrumbsInputs {
        active_kind: kind,
        position_count: islands.unit_count,
        unit_position_count: unit_positions.collision_count,
        hotkey_count: hotkey_units.collision_count,
        view_navigation,
    };
    let breadcrumbs: Vec<Breadcrumb> = breadcrumb_inputs.into();
    let content = match kind {
        CollisionKind::Hotkeys => {
            let inputs = HotkeysContent { list: hotkey_units };
            ContentModel::from(inputs)
        }
        CollisionKind::UnitPositions => {
            let inputs = UnitPositionsContent {
                list: unit_positions,
            };
            ContentModel::from(inputs)
        }
        CollisionKind::Positions => {
            let inputs = PositionsContent { list: islands };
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::app::tests::fixture::identity_reference;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn an_ability_without_a_name_has_the_name_of_its_slot() {
        let reference = identity_reference();
        let catalog = reference.catalog();
        let ability = catalog
            .maybe_identity("Adef")
            .expect("the catalog has the ability");
        let slot_identity = SlotIdentity::Ability {
            ability_identity: ability.into(),
        };

        let resolution = AbilityResolution::from((catalog, slot_identity));

        let slot_name = SlotName::from((catalog, slot_identity));
        assert_eq!(resolution.name, slot_name.text());
    }
}
