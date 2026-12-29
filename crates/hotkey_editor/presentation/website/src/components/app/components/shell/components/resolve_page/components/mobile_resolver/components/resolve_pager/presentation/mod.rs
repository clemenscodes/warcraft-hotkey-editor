use super::model::ResolvePagerModel;
use crate::components::app::components::shell::components::scroll_intent::FooterIntent;
use crate::components::app::components::shell::components::snap_pager::{
    PagerCallbacks, SnapPager,
};
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{
    EventHandler, MountedEvent, ReadableExt, WritableExt, use_drop, use_effect, use_hook,
    use_reactive,
};
use dioxus::web::WebEventExt;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

const CARD_SELECTOR: &str = ".move-pager-card-host, .unresolved-pager-card-host";

pub(super) struct ResolvePagerPresentation {
    pub(super) mount_handler: EventHandler<MountedEvent>,
}

impl Layer for ResolvePagerPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ResolvePagerPresentation {
    type Model = ResolvePagerModel;
}

pub(super) fn use_resolve_pager(props: &ResolvePagerModel) -> ResolvePagerPresentation {
    let move_count = props
        .section
        .as_ref()
        .map(|section| section.moves().len())
        .unwrap_or(0);
    let card_count = move_count.saturating_add(props.obstacles.len());
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let rested_card_cell = use_hook(|| Rc::new(Cell::<usize>::new(0)));

    let effect_snap_pager = snap_pager.clone();
    let effect_rested_card = rested_card_cell.clone();
    use_effect(use_reactive!(|card_count| {
        let last_card = card_count.saturating_sub(1);
        let rested_index = effect_rested_card.get().min(last_card);
        effect_rested_card.set(rested_index);
        let snap_pager = effect_snap_pager.borrow();
        snap_pager.iter().for_each(|pager| {
            pager.align(rested_index, 0.0);
        });
    }));

    let footer_concealment = use_editor_state().footer_concealment();
    let footer_intent = use_hook(|| Rc::new(Cell::new(FooterIntent::default())));
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let element = event.data().as_web_event();
        let settled_card = rested_card_cell.clone();
        let scroll_footer_intent = footer_intent.clone();
        let callbacks = PagerCallbacks::from((
            move |card_index| settled_card.set(card_index),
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
        *snap_pager.borrow_mut() = Some(pager);
    });
    ResolvePagerPresentation { mount_handler }
}
