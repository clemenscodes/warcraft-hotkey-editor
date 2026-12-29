use super::model::ConflictPagerModel;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use crate::components::app::components::shell::components::scroll_intent::FooterIntent;
use crate::components::app::components::shell::components::snap_pager::{
    PagerCallbacks, SnapPager,
};
use crate::services::collision_selection::context::use_collision_selection;
use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::app_view::CollisionKind;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{
    EventHandler, MountedEvent, ReadableExt, WritableExt, use_drop, use_effect, use_hook,
    use_reactive, use_signal,
};
use dioxus::web::WebEventExt;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

const CARD_SELECTOR: &str = ".island-pager-card-host, .hotkey-pager-card-host, .unit-position-pager-card-host";

pub(super) struct ConflictPagerPresentation {
    pub(super) mount_handler: EventHandler<MountedEvent>,
    pub(super) content: ContentModel,
}

pub(super) fn use_conflict_pager(props: &ConflictPagerModel) -> ConflictPagerPresentation {
    let content = props.content.clone();
    let entry_keys: Vec<String> = match &content {
        ContentModel::Positions(pane) => pane
            .islands()
            .iter()
            .map(|island| island.key().to_owned())
            .collect(),
        ContentModel::Hotkeys(pane) => pane
            .units()
            .iter()
            .map(|unit| unit.key().to_owned())
            .collect(),
        ContentModel::UnitPositions(pane) => pane
            .units()
            .iter()
            .map(|unit| unit.key().to_owned())
            .collect(),
        ContentModel::Clear => Vec::new(),
    };

    let selection = use_collision_selection();
    let (kind, selected_signal) = match content {
        ContentModel::Positions(_) | ContentModel::Clear => {
            (CollisionKind::Positions, selection.selected_island())
        }
        ContentModel::Hotkeys(_) => (CollisionKind::Hotkeys, selection.selected_hotkey_unit()),
        ContentModel::UnitPositions(_) => (
            CollisionKind::UnitPositions,
            selection.selected_unit_position(),
        ),
    };
    let view_navigation = use_view_navigation();
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let rested_card = use_signal(|| None::<usize>);
    let settled_key = use_hook(|| Rc::new(RefCell::new(None::<String>)));

    let settle_entry_keys = entry_keys.clone();
    let mut settle_rested_card = rested_card;
    let settle_settled_key = settled_key.clone();
    use_effect(move || {
        let Some(card_index) = *settle_rested_card.read() else {
            return;
        };
        settle_rested_card.set(None);
        let settled_entry = settle_entry_keys.get(card_index).cloned();
        settle_settled_key.borrow_mut().clone_from(&settled_entry);
        let next_entry = settled_entry.filter(|key| selected_signal.peek().as_ref() != Some(key));
        next_entry
            .into_iter()
            .for_each(|key| view_navigation.select_collision_entry(kind, key));
    });

    let effect_entry_keys = entry_keys.clone();
    let selected_key = selected_signal.read().clone();
    let effect_snap_pager = snap_pager.clone();
    let effect_settled_key = settled_key.clone();
    use_effect(use_reactive!(|(effect_entry_keys, selected_key)| {
        let settle_echo = selected_key.is_some() && *effect_settled_key.borrow() == selected_key;
        if settle_echo {
            return;
        }
        let matched_index = selected_key
            .as_ref()
            .and_then(|key| effect_entry_keys.iter().position(|entry| entry == key))
            .unwrap_or(0);
        let snap_pager = effect_snap_pager.borrow();
        snap_pager.iter().for_each(|pager| {
            pager.align(matched_index, 0.0);
        });
    }));

    let mounted_entry_keys = entry_keys;
    let footer_concealment = use_editor_state().footer_concealment();
    let footer_intent = use_hook(|| Rc::new(Cell::new(FooterIntent::default())));
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let element = event.data().as_web_event();
        let scroll_footer_intent = footer_intent.clone();
        let callbacks = PagerCallbacks::from((
            move |card_index| {
                let mut settled_card = rested_card;
                settled_card.set(Some(card_index));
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
            |_edge| {},
        ));
        let pager = SnapPager::attach(element, CARD_SELECTOR, callbacks);
        let matched_index = selected_signal
            .peek()
            .as_ref()
            .and_then(|key| mounted_entry_keys.iter().position(|entry| entry == key))
            .unwrap_or(0);
        pager.align(matched_index, 0.0);
        *snap_pager.borrow_mut() = Some(pager);
    });

    ConflictPagerPresentation {
        mount_handler,
        content,
    }
}
