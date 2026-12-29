use super::model::TemplateCardModel;
use crate::services::browser_page::resolve_event_element;
use dioxus::prelude::{EventHandler, MouseEvent, ScrollEvent, WritableExt, use_hook, use_signal};
use dioxus::web::WebEventExt;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) const PREVIEW_GRID_COUNT: usize = 2;

pub(super) struct TemplateCardPresentation {
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) scroll_handler: EventHandler<ScrollEvent>,
    pub(super) active_grid_index: usize,
}

impl Layer for TemplateCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for TemplateCardPresentation {
    type Model = TemplateCardModel;
}

pub(super) fn use_template_card(props: &TemplateCardModel) -> TemplateCardPresentation {
    let adoption_handler = props.adoption_handler;
    let click_handler = EventHandler::new(move |_event: MouseEvent| adoption_handler.call(()));
    let active_grid_index_signal = use_signal::<usize>(|| 0);
    let scroll_handler = use_hook(|| {
        let mut active_grid_index_writer = active_grid_index_signal;
        EventHandler::new(move |event: ScrollEvent| {
            let web_event = event.data().as_web_event();
            let carousel_element = resolve_event_element(&web_event);
            let carousel_client_width = carousel_element.client_width();
            let scroll_center = carousel_element.scroll_left() + carousel_client_width / 2;
            let raw_index = scroll_center.checked_div(carousel_client_width);
            let grid_index = raw_index.map(|raw_index| usize::try_from(raw_index).unwrap_or(0));
            active_grid_index_writer.set(grid_index.unwrap_or(0));
        })
    });
    let active_grid_index = active_grid_index_signal();
    TemplateCardPresentation {
        click_handler,
        scroll_handler,
        active_grid_index,
    }
}
