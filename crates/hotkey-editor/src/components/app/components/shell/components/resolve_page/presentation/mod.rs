use super::model::ResolvePageModel;
use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use crate::components::app::components::shell::components::icons::ResolvedIcon;
use crate::services::announcer::context::use_announcer;
use crate::services::customkeys::context::{use_custom_keys_service, use_loaded_keys};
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
use std::collections::{HashMap, HashSet};
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::{CascadePlan, GridCoordinate, GridSlotId, MoveReason};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AbilityDisplay {
    object_id: WarcraftObjectId,
    name: String,
    icon_url: Option<String>,
}

impl From<GridSlotId> for AbilityDisplay {
    fn from(slot_id: GridSlotId) -> Self {
        let object_id = slot_id.id();
        let icon = ResolvedIcon::lookup(object_id);
        let icon_url = icon.icon_url().map(str::to_owned);
        let name = match icon.name() {
            Some(name) => name.to_owned(),
            None => slot_id.display_name(None, None),
        };
        Self {
            object_id,
            name,
            icon_url,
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

    pub fn from_entry_slug(slug: &str) -> Option<Self> {
        match slug {
            "fights" => Some(Self::Fight),
            "gap-pulls" => Some(Self::GapPull),
            "spills" => Some(Self::Spill),
            "swaps" => Some(Self::Swap),
            _ => None,
        }
    }

    pub fn from_title(title: &str) -> Option<Self> {
        match title {
            "Fights" => Some(Self::Fight),
            "Gap pulls" => Some(Self::GapPull),
            "Spills" => Some(Self::Spill),
            "Swaps" => Some(Self::Swap),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReasonKind {
    Fight,
    GapPull,
    Spill,
    Swap,
    Stuck,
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
    carrier_unit_ids: Vec<WarcraftObjectId>,
    is_swap: bool,
    category: MoveCategory,
}

impl From<&MoveReason> for ReasonParts {
    fn from(reason: &MoveReason) -> Self {
        match reason {
            MoveReason::Fight {
                anchor_slot,
                anchor_carrier_unit_ids,
            } => {
                let anchor = AbilityDisplay::from(*anchor_slot);
                let carrier_unit_ids: Vec<WarcraftObjectId> = anchor_carrier_unit_ids.to_vec();
                let anchor_carrier_count = carrier_unit_ids.len();
                Self {
                    label: "Fight",
                    partner_ability: Some(anchor),
                    carrier_count: Some(anchor_carrier_count),
                    carrier_unit_ids,
                    is_swap: false,
                    category: MoveCategory::Fight,
                }
            }
            MoveReason::Swap { swapped_with } => {
                let partner = AbilityDisplay::from(*swapped_with);
                Self {
                    label: "Swap",
                    partner_ability: Some(partner),
                    carrier_count: None,
                    carrier_unit_ids: Vec::new(),
                    is_swap: true,
                    category: MoveCategory::Swap,
                }
            }
            MoveReason::Spill { .. } => Self {
                label: "Spill",
                partner_ability: None,
                carrier_count: None,
                carrier_unit_ids: Vec::new(),
                is_swap: false,
                category: MoveCategory::Spill,
            },
            MoveReason::GapPull { .. } => Self {
                label: "Gap pull",
                partner_ability: None,
                carrier_count: None,
                carrier_unit_ids: Vec::new(),
                is_swap: false,
                category: MoveCategory::GapPull,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MoveView {
    mover: AbilityDisplay,
    mover_carriers: usize,
    mover_unit_id: Option<WarcraftObjectId>,
    mover_carrier_unit_ids: Vec<WarcraftObjectId>,
    from: GridCoordinate,
    to: GridCoordinate,
    reason: ReasonParts,
}

impl MoveView {
    fn contributor_count(&self) -> usize {
        let rival_carriers = self.reason.carrier_count.unwrap_or(0);
        self.mover_carriers.max(rival_carriers)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UnresolvedView {
    ability: AbilityDisplay,
    carrier_count: usize,
    carrier_unit_ids: Vec<WarcraftObjectId>,
    position: GridCoordinate,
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
    pub fn move_count(&self) -> usize {
        let mut total: usize = 0;
        for section in &self.sections {
            total += section.moves.len();
        }
        total
    }

    pub fn build(plan: &CascadePlan) -> Self {
        let plan_moves = plan.moves();
        let mut moves_by_slot = HashMap::new();
        for planned_move in plan_moves {
            let slot_key = planned_move.slot_id().id();
            moves_by_slot.insert(slot_key, planned_move);
        }
        let mut consumed_swap_slots: HashSet<WarcraftObjectId> = HashSet::new();
        let mut moves: Vec<MoveView> = Vec::with_capacity(plan.move_count());
        for planned_move in plan_moves {
            let mover_slot_key = planned_move.slot_id().id();
            if consumed_swap_slots.contains(&mover_slot_key) {
                continue;
            }
            let mover = AbilityDisplay::from(planned_move.slot_id());
            let mover_carriers = planned_move.carrier_count();
            let carrier_objects = planned_move.carrier_unit_ids();
            let mover_carrier_unit_ids: Vec<WarcraftObjectId> = carrier_objects.to_vec();
            let mover_unit_id = mover_carrier_unit_ids.first().copied();
            let from = planned_move.old_position();
            let to = planned_move.new_position();
            let mut reason = ReasonParts::from(planned_move.reason());
            if let MoveReason::Swap { swapped_with } = planned_move.reason() {
                let partner_key = swapped_with.id();
                consumed_swap_slots.insert(partner_key);
                if let Some(partner_move) = moves_by_slot.get(&partner_key) {
                    let partner_carrier_objects = partner_move.carrier_unit_ids();
                    let partner_carrier_unit_ids: Vec<WarcraftObjectId> =
                        partner_carrier_objects.to_vec();
                    let partner_carrier_count = partner_move.carrier_count();
                    reason.carrier_count = Some(partner_carrier_count);
                    reason.carrier_unit_ids = partner_carrier_unit_ids;
                }
            }
            let move_view = MoveView {
                mover,
                mover_carriers,
                mover_unit_id,
                mover_carrier_unit_ids,
                from,
                to,
                reason,
            };
            moves.push(move_view);
        }
        let mut obstacles: Vec<UnresolvedView> = Vec::with_capacity(plan.unresolved_count());
        for stuck in plan.unresolved() {
            let ability = AbilityDisplay::from(stuck.slot_id());
            let position = stuck.collision_position();
            let carrier_count = stuck.carrier_count();
            let carrier_objects = stuck.carrier_unit_ids();
            let carrier_unit_ids: Vec<WarcraftObjectId> = carrier_objects.to_vec();
            let unresolved_view = UnresolvedView {
                ability,
                carrier_count,
                carrier_unit_ids,
                position,
            };
            obstacles.push(unresolved_view);
        }
        let sections = Self::group_into_sections(moves);
        Self {
            sections,
            obstacles,
        }
    }

    fn group_into_sections(moves: Vec<MoveView>) -> Vec<MoveSection> {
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
                group.sort_by(|left, right| {
                    let left_contributors = left.contributor_count();
                    let right_contributors = right.contributor_count();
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
        let selection = selected_slug.and_then(MoveCategory::from_entry_slug);
        let selected_exists = selection
            .map(|category| {
                self.sections
                    .iter()
                    .any(|section| section.category == category)
            })
            .unwrap_or(false);
        let active_category = if selected_exists {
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
pub struct MiniGridPlacement {
    coordinate: GridCoordinate,
    icon_url: Option<String>,
    name: String,
}

impl From<(GridCoordinate, Option<String>, String)> for MiniGridPlacement {
    fn from((coordinate, icon_url, name): (GridCoordinate, Option<String>, String)) -> Self {
        Self {
            coordinate,
            icon_url,
            name,
        }
    }
}

impl MiniGridPlacement {
    pub fn coordinate(&self) -> GridCoordinate {
        self.coordinate
    }

    pub fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct CountLine {
    pub(super) move_count: usize,
    pub(super) unresolved_count: usize,
}

impl From<Option<&PlanView>> for CountLine {
    fn from(plan: Option<&PlanView>) -> Self {
        let move_count = plan.map(PlanView::move_count).unwrap_or(0);
        let unresolved_count = plan.map(|view| view.obstacles.len()).unwrap_or(0);
        Self {
            move_count,
            unresolved_count,
        }
    }
}

pub(super) struct ActivePlanView {
    pub(super) breadcrumbs: Vec<BreadcrumbView>,
    pub(super) section: Option<MoveSection>,
    pub(super) obstacles: Vec<UnresolvedView>,
}

pub(super) struct ActivePlanInputs<'a> {
    pub(super) plan: &'a PlanView,
    pub(super) selected_slug: Option<&'a str>,
    pub(super) view_navigation: ViewNavigationContext,
}

impl From<ActivePlanInputs<'_>> for ActivePlanView {
    fn from(inputs: ActivePlanInputs<'_>) -> Self {
        let ActivePlanInputs {
            plan,
            selected_slug,
            view_navigation,
        } = inputs;
        let active = plan.active_section(selected_slug);
        let active_category = active.map(|section| section.category);
        let mut breadcrumb_list: Vec<BreadcrumbView> = Vec::with_capacity(plan.sections.len());
        for section in &plan.sections {
            let category = section.category;
            let is_active = active_category == Some(category);
            let label = section.title.to_owned();
            let count = section.moves.len();
            let onclick = EventHandler::new(move |_event: MouseEvent| {
                let slug = category.entry_slug().to_owned();
                view_navigation.select_move_category(slug);
            });
            let breadcrumb = BreadcrumbView {
                label,
                count,
                active: is_active,
                onclick,
            };
            breadcrumb_list.push(breadcrumb);
        }
        let breadcrumbs = breadcrumb_list;
        let section = active.cloned();
        let obstacles = plan.obstacles.clone();
        Self {
            breadcrumbs,
            section,
            obstacles,
        }
    }
}

impl AbilityDisplay {
    pub fn object_id(&self) -> WarcraftObjectId {
        self.object_id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }
}

impl ReasonParts {
    pub fn label(&self) -> &'static str {
        self.label
    }
    pub fn other_ability(&self) -> Option<&AbilityDisplay> {
        self.partner_ability.as_ref()
    }
    pub fn carrier_count(&self) -> Option<usize> {
        self.carrier_count
    }
    pub fn carrier_unit_ids(&self) -> &[WarcraftObjectId] {
        &self.carrier_unit_ids
    }
    pub fn is_swap(&self) -> bool {
        self.is_swap
    }
    pub fn category(&self) -> MoveCategory {
        self.category
    }
}

impl MoveView {
    pub fn mover(&self) -> &AbilityDisplay {
        &self.mover
    }
    pub fn mover_carriers(&self) -> usize {
        self.mover_carriers
    }
    pub fn mover_unit_id(&self) -> Option<WarcraftObjectId> {
        self.mover_unit_id
    }
    pub fn mover_carrier_unit_ids(&self) -> &[WarcraftObjectId] {
        &self.mover_carrier_unit_ids
    }
    pub fn from(&self) -> GridCoordinate {
        self.from
    }
    pub fn to(&self) -> GridCoordinate {
        self.to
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
    pub fn carrier_unit_ids(&self) -> &[WarcraftObjectId] {
        &self.carrier_unit_ids
    }
    pub fn position(&self) -> GridCoordinate {
        self.position
    }
}

impl MoveSection {
    pub fn category(&self) -> MoveCategory {
        self.category
    }
    pub fn title(&self) -> &'static str {
        self.title
    }
    pub fn moves(&self) -> &[MoveView] {
        &self.moves
    }
}

impl PlanView {
    pub fn sections(&self) -> &[MoveSection] {
        &self.sections
    }
    pub fn obstacles(&self) -> &[UnresolvedView] {
        &self.obstacles
    }
}

pub(super) enum ResolvePagePresentation {
    NoFile,
    Clear,
    Plan(Box<ResolvePlanPresentation>),
}

pub(super) struct ResolvePlanPresentation {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

pub(super) struct ApplyPlan {
    pub(super) run_state: bool,
    pub(super) on_apply: EventHandler<MouseEvent>,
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

fn use_apply_plan() -> ApplyPlan {
    let loaded_keys = use_loaded_keys();
    let custom_keys_service = use_custom_keys_service();
    let announcer = use_announcer();
    let mut run_signal = use_signal(|| false);
    let run_state = *run_signal.read();
    let on_apply = EventHandler::new(move |_event: MouseEvent| {
        if *run_signal.read() {
            return;
        }
        let read_guard = loaded_keys.peek();
        if read_guard.as_ref().is_none() {
            return;
        }
        drop(read_guard);
        run_signal.set(true);
        spawn(async move {
            TimeoutFuture::new(0).await;
            let plan = custom_keys_service.resolve_conflicts();
            let move_count = plan.move_count();
            let unresolved_count = plan.unresolved_count();
            run_signal.set(false);
            let summary = if unresolved_count == 0 {
                format!("Moved {move_count} ability slot(s). No remaining conflicts.")
            } else {
                format!(
                    "Moved {move_count} ability slot(s). {unresolved_count} could not be placed."
                )
            };
            let title = String::from("Cascade applied");
            let announcement =
                Announcement::from((Status::Success, title, Some(summary), Lifetime::default()));
            announcer.dispatch_command(announcement);
        });
    });
    ApplyPlan {
        run_state,
        on_apply,
    }
}

pub(super) fn use_resolve_page(props: &ResolvePageModel) -> ResolvePagePresentation {
    let view_navigation = use_view_navigation();
    let resolve_selection = use_resolve_selection();
    let custom_keys_service = use_custom_keys_service();
    let loaded_keys = use_loaded_keys();
    let selected_move_category = resolve_selection.selected_move_category();
    let entry = props.entry.clone().filter(|value| !value.is_empty());
    use_route_reconcile(entry, view_navigation, resolve_selection);
    let plan_memo = use_memo(move || {
        if loaded_keys.read().is_none() {
            return None;
        }
        let plan = custom_keys_service.resolve_preview();
        let plan_view = PlanView::build(&plan);
        Some(plan_view)
    });
    let apply = use_apply_plan();
    let has_file = loaded_keys.read().is_some();
    let plan_option = plan_memo();
    let counts = CountLine::from(plan_option.as_ref());
    if !has_file {
        return ResolvePagePresentation::NoFile;
    }
    if counts.move_count == 0 && counts.unresolved_count == 0 {
        return ResolvePagePresentation::Clear;
    }
    let plan = plan_option.expect("plan present when a file is loaded");
    let selected_slug = selected_move_category.read().clone();
    let active_inputs = ActivePlanInputs {
        plan: &plan,
        selected_slug: selected_slug.as_deref(),
        view_navigation,
    };
    let active = ActivePlanView::from(active_inputs);
    let move_count = counts.move_count;
    let move_noun = if move_count == 1 { "move" } else { "moves" };
    let moves_text = format!("{move_count} {move_noun}");
    let presentation = ResolvePlanPresentation {
        moves_text,
        unresolved_count: counts.unresolved_count,
        run_state: apply.run_state,
        on_apply: apply.on_apply,
        breadcrumbs: active.breadcrumbs,
        section: active.section,
        obstacles: active.obstacles,
    };
    ResolvePagePresentation::Plan(Box::new(presentation))
}
