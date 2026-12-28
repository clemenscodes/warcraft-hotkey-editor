use super::model::ResolvePageModel;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::icons::ResolvedIcon;
use crate::services::announcer::context::use_announcer;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::context::use_view_navigation;
use crate::services::navigation::view_navigation::ViewNavigationContext;
use crate::services::resolve_selection::ResolveSelection;
use crate::services::resolve_selection::context::use_resolve_selection;
use dioxus::prelude::{
    EventHandler, MouseEvent, ReadableExt, WritableExt, spawn, use_effect, use_memo, use_reactive,
    use_signal,
};
use domain_driven_design_core::command::SynchronousCommandHandler;
use gloo_timers::future::TimeoutFuture;
use keybind_core_command_card::SlotName;
use keybind_core_conflict::plan::CascadePlan;
use keybind_core_conflict::plan::MoveReason;
use keybind_core_slot::SlotIdentity;
use std::collections::{HashMap, HashSet};
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;
use warcraft_core_catalog::Catalog;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AbilityDisplay {
    object_identity: ObjectIdentity,
    name: String,
    icon_address: Option<String>,
}

impl From<(&Catalog, SlotIdentity)> for AbilityDisplay {
    fn from((catalog, slot_identity): (&Catalog, SlotIdentity)) -> Self {
        let object_identity = slot_identity.object_identity();
        let icon = ResolvedIcon::from((catalog, object_identity));
        let icon_address = icon.icon_address().map(str::to_owned);
        let name = icon.name().map_or_else(
            || SlotName::from((catalog, slot_identity)).to_string(),
            str::to_owned,
        );
        Self {
            object_identity,
            name,
            icon_address,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MoveCategory {
    Fight,
    GapPull,
    Spill,
    Swap,
}

impl MoveCategory {
    const ORDER: [Self; 4] = [Self::Fight, Self::GapPull, Self::Spill, Self::Swap];

    pub fn section_title(self) -> &'static str {
        match self {
            Self::Fight => "Fights",
            Self::GapPull => "Gap pulls",
            Self::Spill => "Spills",
            Self::Swap => "Swaps",
        }
    }

    pub fn entry_slug(self) -> &'static str {
        match self {
            Self::Fight => "fights",
            Self::GapPull => "gap-pulls",
            Self::Spill => "spills",
            Self::Swap => "swaps",
        }
    }

    pub fn parse_entry_slug(slug: &str) -> Option<Self> {
        Self::ORDER
            .into_iter()
            .find(|category| category.entry_slug() == slug)
    }

    pub fn parse_title(title: &str) -> Option<Self> {
        Self::ORDER
            .into_iter()
            .find(|category| category.section_title() == title)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReasonKind {
    Fight,
    GapPull,
    Spill,
    Swap,
    StuckState,
}

impl From<MoveCategory> for ReasonKind {
    fn from(category: MoveCategory) -> Self {
        match category {
            MoveCategory::Fight => Self::Fight,
            MoveCategory::GapPull => Self::GapPull,
            MoveCategory::Spill => Self::Spill,
            MoveCategory::Swap => Self::Swap,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReasonParts {
    label: &'static str,
    partner_ability: Option<AbilityDisplay>,
    carrier_count: Option<usize>,
    carrier_unit_identities: Vec<ObjectIdentity>,
    has_swap: bool,
    category: MoveCategory,
}

impl From<(&Catalog, &MoveReason)> for ReasonParts {
    fn from((catalog, reason): (&Catalog, &MoveReason)) -> Self {
        match reason {
            MoveReason::Fight { anchor, carriers } => {
                let anchor = AbilityDisplay::from((catalog, *anchor));
                let carrier_unit_identities: Vec<ObjectIdentity> = carriers.identities().to_vec();
                let anchor_carrier_count = carrier_unit_identities.len();
                Self {
                    label: "Fight",
                    partner_ability: Some(anchor),
                    carrier_count: Some(anchor_carrier_count),
                    carrier_unit_identities,
                    has_swap: false,
                    category: MoveCategory::Fight,
                }
            }
            MoveReason::Swap { counterpart } => {
                let partner = AbilityDisplay::from((catalog, *counterpart));
                Self {
                    label: "Swap",
                    partner_ability: Some(partner),
                    carrier_count: None,
                    carrier_unit_identities: Vec::new(),
                    has_swap: true,
                    category: MoveCategory::Swap,
                }
            }
            MoveReason::Spill { .. } => Self {
                label: "Spill",
                partner_ability: None,
                carrier_count: None,
                carrier_unit_identities: Vec::new(),
                has_swap: false,
                category: MoveCategory::Spill,
            },
            MoveReason::GapPull { .. } => Self {
                label: "Gap pull",
                partner_ability: None,
                carrier_count: None,
                carrier_unit_identities: Vec::new(),
                has_swap: false,
                category: MoveCategory::GapPull,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MoveView {
    mover: AbilityDisplay,
    mover_carrier_count: usize,
    mover_unit_identity: Option<ObjectIdentity>,
    mover_carrier_unit_identities: Vec<ObjectIdentity>,
    origin_coordinate: Coordinate,
    target_coordinate: Coordinate,
    reason: ReasonParts,
}

impl MoveView {
    fn resolve_contributor_count(&self) -> usize {
        let rival_carriers = self.reason.carrier_count.unwrap_or(0);
        self.mover_carrier_count.max(rival_carriers)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UnresolvedView {
    ability: AbilityDisplay,
    carrier_count: usize,
    carrier_unit_identities: Vec<ObjectIdentity>,
    position: Coordinate,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MoveSection {
    category: MoveCategory,
    title: &'static str,
    moves: Vec<MoveView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanView {
    sections: Vec<MoveSection>,
    obstacles: Vec<UnresolvedView>,
}

impl PlanView {
    pub fn compute_move_count(&self) -> usize {
        let mut total: usize = 0;
        for section in &self.sections {
            total += section.moves.len();
        }
        total
    }

    pub fn compose(catalog: &Catalog, plan: &CascadePlan) -> Self {
        let plan_moves = plan.moves();
        let mut slot_moves = HashMap::new();
        for planned_move in plan_moves {
            let slot_key = planned_move
                .node_identity()
                .slot_identity()
                .object_identity();
            slot_moves.insert(slot_key, planned_move);
        }
        let mut consumed_swap_slots: HashSet<ObjectIdentity> = HashSet::new();
        let mut moves: Vec<MoveView> = Vec::with_capacity(plan.moves().len());
        for planned_move in plan_moves {
            let mover_slot_key = planned_move
                .node_identity()
                .slot_identity()
                .object_identity();
            if consumed_swap_slots.contains(&mover_slot_key) {
                continue;
            }
            let mover = AbilityDisplay::from((
                catalog,
                planned_move.node_identity().slot_identity(),
            ));
            let mover_carrier_count = planned_move.carriers().count();
            let carrier_objects = planned_move.carriers().identities();
            let mover_carrier_unit_identities: Vec<ObjectIdentity> = carrier_objects.to_vec();
            let mover_unit_identity = mover_carrier_unit_identities.first().copied();
            let origin_coordinate = planned_move.source();
            let target_coordinate = planned_move.target();
            let mut reason = ReasonParts::from((catalog, planned_move.reason()));
            if let MoveReason::Swap { counterpart } = planned_move.reason() {
                let partner_key = counterpart.object_identity();
                consumed_swap_slots.insert(partner_key);
                let partner_move = slot_moves.get(&partner_key);
                let partner_carriers = partner_move.map(|partner_move| partner_move.carriers());
                reason.carrier_count = partner_carriers.map(|carriers| carriers.count());
                let partner_units = partner_carriers.map(|carriers| carriers.identities().to_vec());
                reason.carrier_unit_identities = partner_units.unwrap_or_default();
            }
            let move_view = MoveView {
                mover,
                mover_carrier_count,
                mover_unit_identity,
                mover_carrier_unit_identities,
                origin_coordinate,
                target_coordinate,
                reason,
            };
            moves.push(move_view);
        }
        let mut obstacles: Vec<UnresolvedView> = Vec::with_capacity(plan.unresolved_slots().len());
        for stuck_state in plan.unresolved_slots() {
            let ability = AbilityDisplay::from((
                catalog,
                stuck_state.node_identity().slot_identity(),
            ));
            let position = stuck_state.coordinate();
            let carrier_count = stuck_state.carriers().count();
            let carrier_objects = stuck_state.carriers().identities();
            let carrier_unit_identities: Vec<ObjectIdentity> = carrier_objects.to_vec();
            let unresolved_view = UnresolvedView {
                ability,
                carrier_count,
                carrier_unit_identities,
                position,
            };
            obstacles.push(unresolved_view);
        }
        let sections = Self::compose_sections(moves);
        Self {
            sections,
            obstacles,
        }
    }

    fn compose_sections(moves: Vec<MoveView>) -> Vec<MoveSection> {
        let mut sections: Vec<MoveSection> = Vec::new();
        for category in MoveCategory::ORDER {
            let mut group: Vec<MoveView> = Vec::new();
            for move_view in &moves {
                if move_view.reason.category == category {
                    let move_clone = move_view.clone();
                    group.push(move_clone);
                }
            }
            if category == MoveCategory::Fight {
                group.sort_by(|left_side, right| {
                    let left_contributors = left_side.resolve_contributor_count();
                    let right_contributors = right.resolve_contributor_count();
                    right_contributors.cmp(&left_contributors)
                });
            }
            if !group.is_empty() {
                let title = category.section_title();
                let section = MoveSection {
                    category,
                    title,
                    moves: group,
                };
                sections.push(section);
            }
        }
        sections
    }

    pub fn active_section(&self, selected_slug: Option<&str>) -> Option<&MoveSection> {
        let selection = selected_slug.and_then(MoveCategory::parse_entry_slug);
        let selection_presence = selection
            .map(|category| {
                self.sections
                    .iter()
                    .any(|section| section.category == category)
            })
            .unwrap_or(false);
        let active_category = if selection_presence {
            selection
        } else {
            self.sections.first().map(|section| section.category)
        };
        active_category.and_then(|category| {
            self.sections
                .iter()
                .find(|section| section.category == category)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MiniGridPosition {
    coordinate: Coordinate,
    icon_address: Option<String>,
}

impl From<(Coordinate, Option<String>)> for MiniGridPosition {
    fn from((coordinate, icon_address): (Coordinate, Option<String>)) -> Self {
        Self {
            coordinate,
            icon_address,
        }
    }
}

impl MiniGridPosition {
    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    pub fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct CountLine {
    pub(super) move_count: usize,
    pub(super) unresolved_count: usize,
}

impl From<&PlanView> for CountLine {
    fn from(plan: &PlanView) -> Self {
        let move_count = plan.compute_move_count();
        let unresolved_count = plan.obstacles.len();
        Self {
            move_count,
            unresolved_count,
        }
    }
}

pub(super) struct ActivePlanView {
    pub(super) breadcrumbs: Vec<Breadcrumb>,
    pub(super) section: Option<MoveSection>,
    pub(super) obstacles: Vec<UnresolvedView>,
}

pub(super) struct ActivePlanInputs<'frame> {
    pub(super) plan: &'frame PlanView,
    pub(super) selected_slug: Option<&'frame str>,
    pub(super) view_navigation: ViewNavigationContext,
}

impl From<ActivePlanInputs<'_>> for ActivePlanView {
    fn from(inputs: ActivePlanInputs<'_>) -> Self {
        let ActivePlanInputs {
            plan,
            selected_slug,
            view_navigation,
        } = inputs;
        let selected_section = plan.active_section(selected_slug);
        let active_category = selected_section.map(|section| section.category);
        let mut breadcrumb_list: Vec<Breadcrumb> = Vec::with_capacity(plan.sections.len());
        for section in &plan.sections {
            let category = section.category;
            let activity = active_category == Some(category);
            let label = section.title.to_owned();
            let count = section.moves.len();
            let click_handler = EventHandler::new(move |_event: MouseEvent| {
                let slug = category.entry_slug().to_owned();
                view_navigation.select_move_category(slug);
            });
            let breadcrumb = Breadcrumb {
                label,
                count,
                activity: activity,
                click_handler,
            };
            breadcrumb_list.push(breadcrumb);
        }
        let breadcrumbs = breadcrumb_list;
        let section = selected_section.cloned();
        let obstacles = plan.obstacles.clone();
        Self {
            breadcrumbs,
            section,
            obstacles,
        }
    }
}

impl AbilityDisplay {
    pub fn object_identity(&self) -> ObjectIdentity {
        self.object_identity
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }
}

impl ReasonParts {
    pub fn label(&self) -> &'static str {
        self.label
    }
    pub fn partner_ability(&self) -> Option<&AbilityDisplay> {
        self.partner_ability.as_ref()
    }
    pub fn carrier_count(&self) -> Option<usize> {
        self.carrier_count
    }
    pub fn carrier_unit_identities(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_identities
    }
    pub fn has_swap(&self) -> bool {
        self.has_swap
    }
    pub fn category(&self) -> MoveCategory {
        self.category
    }
}

impl MoveView {
    pub fn mover(&self) -> &AbilityDisplay {
        &self.mover
    }
    pub fn mover_carrier_count(&self) -> usize {
        self.mover_carrier_count
    }
    pub fn mover_unit_identity(&self) -> Option<ObjectIdentity> {
        self.mover_unit_identity
    }
    pub fn mover_carrier_unit_identities(&self) -> &[ObjectIdentity] {
        &self.mover_carrier_unit_identities
    }
    pub fn origin_coordinate(&self) -> Coordinate {
        self.origin_coordinate
    }
    pub fn target_coordinate(&self) -> Coordinate {
        self.target_coordinate
    }
    pub fn reason(&self) -> &ReasonParts {
        &self.reason
    }
}

impl UnresolvedView {
    pub fn ability(&self) -> &AbilityDisplay {
        &self.ability
    }
    pub fn carrier_count(&self) -> usize {
        self.carrier_count
    }
    pub fn carrier_unit_identities(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_identities
    }
    pub fn position(&self) -> Coordinate {
        self.position
    }
}

impl MoveSection {
    pub fn moves(&self) -> &[MoveView] {
        &self.moves
    }
}

pub(super) enum ResolvePagePresentation {
    Clear,
    Plan(Box<ResolvePlanPresentation>),
}

pub(super) struct ResolvePlanPresentation {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub adoption_state: bool,
    pub adoption_handler: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<Breadcrumb>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

pub(super) struct PlanAdoption {
    pub(super) adoption_state: bool,
    pub(super) adoption_handler: EventHandler<MouseEvent>,
}

fn use_route_reconcile(
    entry: Option<String>,
    view_navigation: ViewNavigationContext,
    resolve_selection: ResolveSelection,
) {
    use_effect(use_reactive!(|entry| {
        view_navigation.restore_view(AppView::Resolve);
        let mut selection = resolve_selection.selected_move_category();
        if *selection.peek() != entry {
            selection.set(entry.clone());
        }
    }));
}

fn compose_moves_text(move_count: usize) -> String {
    let move_noun = if move_count == 1 { "move" } else { "moves" };
    format!("{move_count} {move_noun}")
}

fn use_plan_adoption() -> PlanAdoption {
    let custom_keys_service = use_custom_keys_service();
    let announcer = use_announcer();
    let mut adoption_signal = use_signal(|| false);
    let adoption_state = *adoption_signal.read();
    let adoption_handler = EventHandler::new(move |_event: MouseEvent| {
        if *adoption_signal.read() {
            return;
        }
        adoption_signal.set(true);
        spawn(async move {
            TimeoutFuture::new(0).await;
            let plan = custom_keys_service.resolve_conflicts();
            let move_count = plan.moves().len();
            let unresolved_count = plan.unresolved_slots().len();
            adoption_signal.set(false);
            let summary = if unresolved_count == 0 {
                format!("Moved {move_count} ability slot(s). No remaining conflicts.")
            } else {
                format!(
                    "Moved {move_count} ability slot(s). {unresolved_count} found no free cell."
                )
            };
            let title = String::from("Cascade applied");
            let announcement = Announcement::from((
                Status::Success,
                title,
                Some(summary),
                Lifetime::default(),
            ));
            announcer.dispatch_command(announcement);
        });
    });
    PlanAdoption {
        adoption_state,
        adoption_handler,
    }
}

pub(super) fn use_resolve_page(props: &ResolvePageModel) -> ResolvePagePresentation {
    let view_navigation = use_view_navigation();
    let resolve_selection = use_resolve_selection();
    let custom_keys_service = use_custom_keys_service();
    let selected_move_category = resolve_selection.selected_move_category();
    let entry = props.entry.clone().filter(|value| !value.is_empty());
    use_route_reconcile(entry, view_navigation, resolve_selection);
    let plan_memo = use_memo(move || {
        let plan = custom_keys_service.resolve_preview();
        PlanView::compose(custom_keys_service.game_reference().catalog(), &plan)
    });
    let plan_adoption = use_plan_adoption();
    let plan = plan_memo();
    let counts = CountLine::from(&plan);
    if counts.move_count == 0 && counts.unresolved_count == 0 {
        return ResolvePagePresentation::Clear;
    }
    let selected_slug = selected_move_category.read().clone();
    let active_inputs = ActivePlanInputs {
        plan: &plan,
        selected_slug: selected_slug.as_deref(),
        view_navigation,
    };
    let active_plan_view = ActivePlanView::from(active_inputs);
    let move_count = counts.move_count;
    let moves_text = compose_moves_text(move_count);
    let presentation = ResolvePlanPresentation {
        moves_text,
        unresolved_count: counts.unresolved_count,
        adoption_state: plan_adoption.adoption_state,
        adoption_handler: plan_adoption.adoption_handler,
        breadcrumbs: active_plan_view.breadcrumbs,
        section: active_plan_view.section,
        obstacles: active_plan_view.obstacles,
    };
    ResolvePagePresentation::Plan(Box::new(presentation))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::app::tests::fixture::identity_reference;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn a_text_of_one_move_is_singular() {
        let counts = [1, 2];

        let texts = counts.map(compose_moves_text);

        assert_eq!(texts, ["1 move", "2 moves"]);
    }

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

        let display = AbilityDisplay::from((catalog, slot_identity));

        let slot_name = SlotName::from((catalog, slot_identity));
        assert_eq!(display.name, slot_name.text());
    }
}
