use super::components::pager_track::components::pager_page::PagerPageView;
use crate::components::app::components::shell::components::footer_intent::FooterIntent;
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
use pager_paging::PagerPaging;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

mod pager_paging;

const CARD_WINDOW_BUFFER: usize = 3;
const EXTENSION_STEP: usize = 2;
const MAX_MOUNTED_PAGES: usize = 15;
const TRIM_BUFFER: usize = 3;
const CARD_SELECTOR: &str = ".pager-page";

pub(super) struct MobileEditorPresentation {
    pub(super) on_mount: EventHandler<MountedEvent>,
    pub(super) window_pages: Vec<PagerPageView>,
}

pub(super) fn use_mobile_editor() -> MobileEditorPresentation {
    let game_reference = use_game_reference();
    let unit_catalog = use_unit_catalog();
    let unit_ids_memo = use_memo(move || {
        let roster = unit_catalog.roster();
        let ids: Rc<[ObjectIdentity]> = roster
            .entries()
            .iter()
            .map(|entry| entry.identity())
            .collect();
        ids
    });
    let unit_races_memo = use_memo(move || {
        let reference_guard = game_reference.read();
        let catalog = reference_guard.catalog();
        let races: Rc<[Race]> = unit_ids_memo()
            .iter()
            .map(|unit_id| {
                catalog
                    .maybe_object(*unit_id)
                    .and_then(|object| object.maybe_race())
                    .unwrap_or(Race::Neutral)
            })
            .collect();
        races
    });

    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_from_research = editor.selected_from_research();
    let uproot_selection = editor.uproot_selection();
    let navigation = use_view_navigation();
    let selected_unit_id = navigation.selected_unit_id();
    let footer_hidden = editor.footer_hidden();
    let laptop_viewport = use_laptop_viewport();

    let opening_unit_ids = unit_ids_memo.peek().clone();
    let opening_races = unit_races_memo.peek().clone();
    let opening_unit_id = *selected_unit_id.peek();
    let initial_layout = PagerPaging::from(*laptop_viewport.peek());
    let opening_slot = opening_unit_id
        .and_then(|unit_id| opening_unit_ids.iter().position(|id| *id == unit_id))
        .map(|unit_index| initial_layout.find_page(unit_index, &opening_races))
        .and_then(|page_index| isize::try_from(page_index).ok())
        .unwrap_or(0);
    let opening_roster_len = initial_layout.page_count(&opening_races);
    let window = use_signal(|| {
        PagerWindow::centered_on(opening_slot, CARD_WINDOW_BUFFER, opening_roster_len)
    });
    let pending_anchor = use_signal(|| Some(PagerAnchor::aligned(opening_slot)));
    let pager_mount_state = use_signal(|| false);
    let rested_slot = use_signal(|| None::<isize>);
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let settled_slot_cell = use_hook(|| Rc::new(Cell::new(Some(opening_slot))));
    let paging_cell = use_hook(|| Rc::new(Cell::new(initial_layout)));

    let search_dialog_open = editor.search_dialog_open();
    let settle_unit_ids_memo = unit_ids_memo;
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
        let unit_ids = settle_unit_ids_memo.peek().clone();
        let races = unit_races_memo.peek().clone();
        let pager_layout = PagerPaging::from(*laptop_viewport.peek());
        let roster_len = pager_layout.page_count(&races);
        settle_settled_slot.set(Some(settled_slot));
        let first_slot = current_window.first_slot();
        let slots_above = settled_slot - first_slot;
        let Ok(mounted_above) = usize::try_from(slots_above) else {
            return;
        };
        let window_excess = current_window.slot_count() > MAX_MOUNTED_PAGES;
        if window_excess {
            let offset_from_top = settle_snap_pager
                .borrow()
                .as_ref()
                .and_then(|pager| pager.offset_from_top(mounted_above))
                .unwrap_or(0.0);
            let trim_window = PagerWindow::centered_on(settled_slot, TRIM_BUFFER, roster_len);
            settle_window.set(trim_window);
            let page_anchor = PagerAnchor::from((settled_slot, offset_from_top));
            settle_pending_anchor.set(Some(page_anchor));
        }
        if *search_dialog_open.peek() {
            return;
        }
        let Some(settled_page) = RosterSlot::unit_index(settled_slot, roster_len) else {
            return;
        };
        let settled_unit_index = pager_layout.find_first_unit(settled_page, &races);
        let Some(settled_unit_id) = unit_ids.get(settled_unit_index).copied() else {
            return;
        };
        let selected_page = selected_unit_id
            .peek()
            .and_then(|unit_id| unit_ids.iter().position(|id| *id == unit_id))
            .map(|unit_index| pager_layout.find_page(unit_index, &races));
        if selected_page == Some(settled_page) {
            return;
        }
        let mut selected_slot_signal = selected_slot;
        let mut selected_from_research_signal = selected_from_research;
        let mut selected_from_uprooted_signal = uproot_selection;
        if selected_slot_signal.peek().is_some() {
            selected_slot_signal.set(None);
        }
        if *selected_from_research_signal.peek() {
            selected_from_research_signal.set(false);
        }
        if *selected_from_uprooted_signal.peek() {
            selected_from_uprooted_signal.set(false);
        }
        navigation.open_unit(settled_unit_id);
    });

    let jump_unit_ids_memo = unit_ids_memo;
    let mut jump_window = window;
    let mut jump_pending_anchor = pending_anchor;
    let jump_settled_slot = settled_slot_cell.clone();
    let jump_layout = paging_cell.clone();
    use_effect(move || {
        let unit_ids = jump_unit_ids_memo();
        let races = unit_races_memo();
        let pager_layout = PagerPaging::from(*laptop_viewport.read());
        let roster_len = pager_layout.page_count(&races);
        let Some(target_unit_id) = *selected_unit_id.read() else {
            return;
        };
        let Some(target_index) = unit_ids
            .iter()
            .position(|unit_id| *unit_id == target_unit_id)
        else {
            return;
        };
        let target_page = pager_layout.find_page(target_index, &races);
        let current_window = *jump_window.peek();
        let layout_change = jump_layout.get() != pager_layout;
        jump_layout.set(pager_layout);
        let target_slot = if layout_change {
            isize::try_from(target_page).unwrap_or(0)
        } else {
            current_window.find_nearest_slot(target_page, roster_len)
        };
        if !layout_change && jump_settled_slot.get() == Some(target_slot) {
            return;
        }
        jump_settled_slot.set(Some(target_slot));
        let target_window = PagerWindow::centered_on(target_slot, CARD_WINDOW_BUFFER, roster_len);
        jump_window.set(target_window);
        jump_pending_anchor.set(Some(PagerAnchor::aligned(target_slot)));
    });

    let anchor_window = window;
    let mut anchor_request = pending_anchor;
    let anchor_snap_pager = snap_pager.clone();
    use_effect(move || {
        let _ = pager_mount_state.read();
        let current_window = *anchor_window.read();
        let Some(anchor) = *anchor_request.read() else {
            return;
        };
        let slots_above = anchor.slot() - current_window.first_slot();
        let Ok(page_index) = usize::try_from(slots_above) else {
            return;
        };
        let alignment = anchor_snap_pager
            .borrow()
            .as_ref()
            .is_some_and(|pager| pager.place(page_index, anchor.offset_from_top()));
        if alignment {
            anchor_request.set(None);
        }
    });

    let extension_request = use_hook(|| Rc::new(Cell::new(false)));
    let extended_window = window;
    let extended_snap_pager = snap_pager.clone();
    let extension_flag = extension_request.clone();
    use_effect(move || {
        let _ = extended_window.read();
        extension_flag.set(false);
        if let Some(pager) = extended_snap_pager.borrow().as_ref() {
            pager.end_mount_above();
        }
    });
    let extend_snap_pager = snap_pager.clone();
    let on_near_edge = move |edge: PagerEdge| {
        if extension_request.get() {
            return;
        }
        let current_window = *window.peek();
        let pager_layout = PagerPaging::from(*laptop_viewport.peek());
        let roster_len = pager_layout.page_count(&unit_races_memo.peek());
        let extended = match edge {
            PagerEdge::Start => current_window.extended_backward(EXTENSION_STEP, roster_len),
            PagerEdge::End => current_window.extended_forward(EXTENSION_STEP, roster_len),
        };
        if extended == current_window {
            return;
        }
        if edge == PagerEdge::Start
            && let Some(pager) = extend_snap_pager.borrow().as_ref()
        {
            pager.begin_mount_above();
        }
        extension_request.set(true);
        let mut window_signal = window;
        window_signal.set(extended);
    };

    let footer_intent = use_hook(|| Rc::new(Cell::new(FooterIntent::default())));
    let mut mounted_pager = pager_mount_state;
    let on_mount = EventHandler::new(move |event: MountedEvent| {
        let Some(element) = event.data().try_as_web_event() else {
            return;
        };
        let settle_window = window;
        let scroll_footer_intent = footer_intent.clone();
        let near_edge_handler = on_near_edge.clone();
        let callbacks = PagerCallbacks::from((
            move |page_index| {
                let slot = settle_window.peek().slot_at(page_index);
                let mut settled_slot = rested_slot;
                settled_slot.set(Some(slot));
            },
            move |moved_distance| {
                let mut footer_hidden_signal = footer_hidden;
                let mut intent = scroll_footer_intent.get();
                let decision = intent.observe(moved_distance);
                scroll_footer_intent.set(intent);
                let Some(hidden) = decision else {
                    return;
                };
                if *footer_hidden_signal.peek() != hidden {
                    footer_hidden_signal.set(hidden);
                }
            },
            near_edge_handler,
        ));
        let pager = SnapPager::attach(element, CARD_SELECTOR, callbacks);
        *snap_pager.borrow_mut() = Some(pager);
        mounted_pager.set(true);
    });

    let unit_ids = unit_ids_memo();
    let races = unit_races_memo();
    let pager_layout = PagerPaging::from(*laptop_viewport.read());
    let page_count = pager_layout.page_count(&races);
    let current_window = *window.read();
    let window_pages = (0..current_window.slot_count())
        .filter_map(|offset| {
            let slot = current_window.slot_at(offset);
            let page_index = RosterSlot::unit_index(slot, page_count)?;
            let unit_ids = pager_layout.list_page_units(page_index, &unit_ids, &races);
            Some(PagerPageView { unit_ids })
        })
        .collect();

    MobileEditorPresentation {
        on_mount,
        window_pages,
    }
}
