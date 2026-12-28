use super::model::MenuPanelModel;
use dioxus::prelude::EventHandler;

const MAXIMUM_HERO_LEVEL_DISPLAY: u32 = 10;

pub(super) struct HeroLevelMenuOption {
    pub(super) level_index: u32,
    pub(super) close_handler: EventHandler<()>,
}

pub(super) fn compose_hero_level_options(props: &MenuPanelModel) -> Vec<HeroLevelMenuOption> {
    (1..=MAXIMUM_HERO_LEVEL_DISPLAY)
        .map(|level_index| {
            let close_handler = props.close_handler;
            HeroLevelMenuOption {
                level_index,
                close_handler,
            }
        })
        .collect()
}
