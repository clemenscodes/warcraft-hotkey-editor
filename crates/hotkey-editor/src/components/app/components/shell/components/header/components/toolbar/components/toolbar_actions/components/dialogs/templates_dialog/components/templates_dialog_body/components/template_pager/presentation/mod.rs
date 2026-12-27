use super::model::TemplatePagerModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCardView;
use crate::components::app::components::shell::components::snap_pager::{PagerCallbacks, SnapPager};
use dioxus::prelude::{EventHandler, MountedEvent, use_drop, use_hook};
use dioxus::web::WebEventExt;
use std::cell::RefCell;
use std::rc::Rc;
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

const CARD_SELECTOR: &str = ".template-pager-card-host";

pub(super) struct TemplatePagerPresentation {
    pub(super) cards: Vec<TemplateCardView>,
    pub(super) on_mount: EventHandler<MountedEvent>,
}

impl Layer for TemplatePagerPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for TemplatePagerPresentation {
    type Model = TemplatePagerModel;
}

pub(super) fn use_template_pager(props: &TemplatePagerModel) -> TemplatePagerPresentation {
    let cards = props.cards.clone();
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let on_mount = EventHandler::new(move |event: MountedEvent| {
        let Some(element) = event.data().try_as_web_event() else {
            return;
        };
        let callbacks = PagerCallbacks::new(|_card_index| {}, |_moved_distance| {}, |_edge| {});
        let pager = SnapPager::attach(element, CARD_SELECTOR, callbacks);
        *snap_pager.borrow_mut() = Some(pager);
    });
    TemplatePagerPresentation { cards, on_mount }
}
