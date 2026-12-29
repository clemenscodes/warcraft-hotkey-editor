use super::model::PagerSectionModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCardView;
use crate::components::app::components::shell::components::snap_pager::{PagerCallbacks, SnapPager};
use dioxus::prelude::{EventHandler, MountedEvent, use_drop, use_hook};
use dioxus::web::WebEventExt;
use std::cell::RefCell;
use std::rc::Rc;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

const CARD_SELECTOR: &str = ".template-pager-card-host";

pub(super) struct PagerSectionPresentation {
    pub(super) cards: Vec<TemplateCardView>,
    pub(super) mount_handler: EventHandler<MountedEvent>,
}

impl Layer for PagerSectionPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for PagerSectionPresentation {
    type Model = PagerSectionModel;
}

pub(super) fn use_pager_section(props: &PagerSectionModel) -> PagerSectionPresentation {
    let cards = props.cards.clone();
    let snap_pager = use_hook(|| Rc::new(RefCell::new(None::<SnapPager>)));
    let dropped_snap_pager = snap_pager.clone();
    use_drop(move || {
        dropped_snap_pager.borrow_mut().take();
    });
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let element = event.data().as_web_event();
        let callbacks = PagerCallbacks::from((|_card_index| {}, |_moved_distance| {}, |_edge| {}));
        let pager = SnapPager::attach(element, CARD_SELECTOR, callbacks);
        *snap_pager.borrow_mut() = Some(pager);
    });
    PagerSectionPresentation {
        cards,
        mount_handler,
    }
}
