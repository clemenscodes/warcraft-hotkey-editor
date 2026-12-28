use super::components::pager_track::components::pager_page::PagerPageView;
use crate::components::app::components::shell::components::scroll_intent::FooterIntent;
use crate::components::app::components::shell::components::snap_pager::{
    PagerAnchor, PagerCallbacks, PagerEdge, PagerWindow, RosterSlot, SnapPager,
};
use crate::services::editor_state::context::use_editor_state;
use crate::services::game_reference::use_game_reference;
use crate::services::navigation::context::use_view_navigation;
use crate::services::unit_catalog::context::use_unit_catalog;
use crate::services::viewport::use_laptop_viewport;
use dioxus::prelude::{
    EventHandler, MountedEvent, ReadableExt, WritableExt, use_drop, use_effect, use_hook, use_memo,
    use_signal,
};
use dioxus::web::WebEventExt;
use pager_movement::PagerMovement;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

mod pager_movement;

const CARD_WINDOW_BUFFER: usize = 3;
const EXTENSION_STEP: usize = 2;
const MAXIMUM_MOUNTED_PAGES: usize = 15;
const TRIM_BUFFER: usize = 3;
const CARD_SELECTOR: &str = ".pager-page";

pub(super) struct MobileEditorPresentation {
    pub(super) mount_handler: EventHandler<MountedEvent>,
    pub(super) window_pages: Vec<PagerPageView>,
}

pub(super) fn use_mobile_editor() -> MobileEditorPresentation {
    let game_reference = use_game_reference();
    let unit_catalog = use_unit_catalog();
    let unit_identities_memo = use_memo(move || {
        let roster = unit_catalog.roster();
        let identities: Rc<[ObjectIdentity]> = roster
            .entries()
            .iter()
            .map(|entry| entry.identity())
            .collect();
        identities
    });
    let unit_races_memo = use_memo(move || {
        let reference_guard = game_reference.read();
        let catalog = reference_guard.catalog();
        let races: Rc<[Race]> = unit_identities_memo()
            .iter()
            .map(|unit_identity| {
                catalog
                    .maybe_object(*unit_identity)
                    .and_then(|object| object.maybe_race())
                    .unwrap_or(Race::Neutral)
            })
            .collect();
        races
    });

    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let research_selection = editor.research_selection();
    let uproot_selection = editor.uproot_selection();
    let navigation = use_view_navigation();
    let selected_unit_identity = navigation.selected_unit_identity();
    let footer_concealment = editor.footer_concealment();
    let laptop_viewport = use_laptop_viewport();

    let initial_unit_identities = unit_identities_memo.peek().clone();
    let initial_races = unit_races_memo.peek().clone();
    let initial_unit_identity = *selected_unit_identity.peek();
    let initial_layout = PagerMovement::from(*laptop_viewport.peek());
    let initial_slot = initial_unit_identity
        .and_then(|unit_identity| {
            initial_unit_identities
                .iter()
                .position(|identity| *identity == unit_identity)
        })
        .map(|unit_index| initial_layout.resolve_page_index(unit_index, &initial_races))
        .map(|page_index| isize::try_from(page_index).unwrap_or(0))
        .unwrap_or(0);
    let initial_roster_length = initial_layout.page_count(&initial_races);
    let window = use_signal(|| {
        PagerWindow::centered_window(initial_slot, CARD_WINDOW_BUFFER, initial_roster_length)
    });
    let pending_anchor = use_signal(|| Some(PagerAnchor::aligned_card(initial_slot)));
    let pager_mount_state = use_signal(|| false);
    let rested_slot = use_signal(|| None::<isize>);
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let settled_slot_cell = use_hook(|| Rc::new(Cell::new(Some(initial_slot))));
    let movement_cell = use_hook(|| Rc::new(Cell::new(initial_layout)));

    let search_dialog_state = editor.search_dialog_state();
    let settle_unit_identities_memo = unit_identities_memo;
    let mut settle_rested_slot = rested_slot;
    let mut settle_window = window;
    let mut settle_pending_anchor = pending_anchor;
    let settle_settled_slot = settled_slot_cell.clone();
    let settle_snap_pager = snap_pager.clone();
    use_effect(move || {
        let Some(settled_slot) = *settle_rested_slot.read() else {
            return;
        };
        settle_rested_slot.set(None);
        let current_window = *settle_window.peek();
        let unit_identities = settle_unit_identities_memo.peek().clone();
        let races = unit_races_memo.peek().clone();
        let pager_layout = PagerMovement::from(*laptop_viewport.peek());
        let roster_length = pager_layout.page_count(&races);
        settle_settled_slot.set(Some(settled_slot));
        let first_slot = current_window.first_slot();
        let preceding_slot_count = settled_slot - first_slot;
        let preceding_page_count = usize::try_from(preceding_slot_count).unwrap_or(0);
        let window_excess = current_window.slot_count() > MAXIMUM_MOUNTED_PAGES;
        if window_excess {
            let top_offset = settle_snap_pager
                .borrow()
                .as_ref()
                .and_then(|pager| pager.resolve_top_offset(preceding_page_count))
                .unwrap_or(0.0);
            let trim_window = PagerWindow::centered_window(
                settled_slot,
                TRIM_BUFFER,
                roster_length,
            );
            settle_window.set(trim_window);
            let page_anchor = PagerAnchor::from((settled_slot, top_offset));
            settle_pending_anchor.set(Some(page_anchor));
        }
        if *search_dialog_state.peek() {
            return;
        }
        let settled_page = RosterSlot::unit_index(settled_slot, roster_length);
        let selected_page = selected_unit_identity
            .peek()
            .and_then(|unit_identity| {
                unit_identities
                    .iter()
                    .position(|identity| *identity == unit_identity)
            })
            .map(|unit_index| pager_layout.resolve_page_index(unit_index, &races));
        if selected_page == settled_page {
            return;
        }
        let settled_unit = settled_page.and_then(|settled_page| {
            let unit_index = pager_layout.resolve_first_unit(settled_page, &races);
            unit_identities.get(unit_index).copied()
        });
        let mut selected_slot_signal = selected_slot;
        let mut research_selection_signal = research_selection;
        let mut uprooted_selection_signal = uproot_selection;
        selected_slot_signal.set(None);
        research_selection_signal.set(false);
        uprooted_selection_signal.set(false);
        navigation.open_unit(settled_unit.expect("a page of the roster has a unit"));
    });

    let jump_unit_identities_memo = unit_identities_memo;
    let mut jump_window = window;
    let mut jump_pending_anchor = pending_anchor;
    let jump_settled_slot = settled_slot_cell.clone();
    let jump_layout = movement_cell.clone();
    use_effect(move || {
        let unit_identities = jump_unit_identities_memo();
        let races = unit_races_memo();
        let pager_layout = PagerMovement::from(*laptop_viewport.read());
        let roster_length = pager_layout.page_count(&races);
        let target_unit_identity = *selected_unit_identity.read();
        let target_index = unit_identities
            .iter()
            .position(|unit_identity| Some(*unit_identity) == target_unit_identity);
        let Some(target_index) = target_index else {
            return;
        };
        let target_page = pager_layout.resolve_page_index(target_index, &races);
        let current_window = *jump_window.peek();
        let layout_change = jump_layout.get() != pager_layout;
        jump_layout.set(pager_layout);
        let target_slot = if layout_change {
            isize::try_from(target_page).unwrap_or(0)
        } else {
            current_window.resolve_nearest_slot(target_page, roster_length)
        };
        if !layout_change && jump_settled_slot.get() == Some(target_slot) {
            return;
        }
        jump_settled_slot.set(Some(target_slot));
        let target_window = PagerWindow::centered_window(
            target_slot,
            CARD_WINDOW_BUFFER,
            roster_length,
        );
        jump_window.set(target_window);
        jump_pending_anchor.set(Some(PagerAnchor::aligned_card(target_slot)));
    });

    let anchor_window = window;
    let mut anchor_request = pending_anchor;
    let anchor_snap_pager = snap_pager.clone();
    use_effect(move || {
        drop(pager_mount_state.read());
        let current_window = *anchor_window.read();
        let Some(anchor) = *anchor_request.read() else {
            return;
        };
        let preceding_slot_count = anchor.slot() - current_window.first_slot();
        let snap_pager = anchor_snap_pager.borrow();
        let alignment = usize::try_from(preceding_slot_count).is_ok_and(|page_index| {
            let snap_pager = snap_pager.as_ref();
            snap_pager.is_some_and(|pager| pager.align(page_index, anchor.top_offset()))
        });
        let aligned_card = alignment.then_some(anchor);
        aligned_card
            .iter()
            .for_each(|_anchor| anchor_request.set(None));
    });

    let extension_request = use_hook(|| Rc::new(Cell::new(false)));
    let extended_window = window;
    let extended_snap_pager = snap_pager.clone();
    let extension_flag = extension_request.clone();
    use_effect(move || {
        drop(extended_window.read());
        extension_flag.set(false);
        let snap_pager = extended_snap_pager.borrow();
        snap_pager.iter().for_each(SnapPager::align_top_card);
    });
    let extend_snap_pager = snap_pager.clone();
    let near_edge_handler = move |edge: PagerEdge| {
        let current_window = *window.peek();
        let pager_layout = PagerMovement::from(*laptop_viewport.peek());
        let roster_length = pager_layout.page_count(&unit_races_memo.peek());
        let extended_window = match edge {
            PagerEdge::Start => current_window.extend_backward(EXTENSION_STEP, roster_length),
            PagerEdge::End => current_window.extend_forward(EXTENSION_STEP, roster_length),
        };
        if extension_request.get() || extended_window == current_window {
            return;
        }
        if edge == PagerEdge::Start
            && let Some(pager) = extend_snap_pager.borrow().as_ref()
        {
            pager.mark_top_card();
        }
        extension_request.set(true);
        let mut window_signal = window;
        window_signal.set(extended_window);
    };

    let footer_intent = use_hook(|| Rc::new(Cell::new(FooterIntent::default())));
    let mut mounted_pager = pager_mount_state;
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let element = event.data().as_web_event();
        let settle_window = window;
        let scroll_footer_intent = footer_intent.clone();
        let near_edge_handler = near_edge_handler.clone();
        let callbacks = PagerCallbacks::from((
            move |page_index| {
                let slot = settle_window.peek().resolve_slot(page_index);
                let mut settled_slot = rested_slot;
                settled_slot.set(Some(slot));
            },
            move |moved_distance| {
                let mut footer_concealment_signal = footer_concealment;
                let mut intent = scroll_footer_intent.get();
                let decision = intent.observe(moved_distance);
                scroll_footer_intent.set(intent);
                let Some(concealment) = decision else {
                    return;
                };
                if *footer_concealment_signal.peek() != concealment {
                    footer_concealment_signal.set(concealment);
                }
            },
            near_edge_handler,
        ));
        let pager = SnapPager::attach(element, CARD_SELECTOR, callbacks);
        *snap_pager.borrow_mut() = Some(pager);
        mounted_pager.set(true);
    });

    let unit_identities = unit_identities_memo();
    let races = unit_races_memo();
    let pager_layout = PagerMovement::from(*laptop_viewport.read());
    let page_count = pager_layout.page_count(&races);
    let current_window = *window.read();
    let window_pages = (0..current_window.slot_count())
        .filter_map(|offset| {
            let slot = current_window.resolve_slot(offset);
            let page_index = RosterSlot::unit_index(slot, page_count);
            page_index.map(|page_index| PagerPageView {
                unit_identities: pager_layout.list_page_units(page_index, &unit_identities, &races),
            })
        })
        .collect();

    MobileEditorPresentation {
        mount_handler,
        window_pages,
    }
}
