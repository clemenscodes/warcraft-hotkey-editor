use super::model::HeroLevelOptionModel;
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct HeroLevelOptionPresentation {
    pub(super) activity: bool,
    pub(super) label: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl Layer for HeroLevelOptionPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for HeroLevelOptionPresentation {
    type Model = HeroLevelOptionModel;
}

pub(super) fn use_hero_level_option(props: &HeroLevelOptionModel) -> HeroLevelOptionPresentation {
    let mut selected_hero_level = use_editor_state().selected_hero_level();
    let level_index = props.level_index;
    let activity = level_index == *selected_hero_level.read();
    let label = format!("Level {level_index}");
    let close_handler = props.close_handler;
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        selected_hero_level.set(level_index);
        close_handler.call(());
    });
    HeroLevelOptionPresentation {
        activity,
        label,
        click_handler,
    }
}
