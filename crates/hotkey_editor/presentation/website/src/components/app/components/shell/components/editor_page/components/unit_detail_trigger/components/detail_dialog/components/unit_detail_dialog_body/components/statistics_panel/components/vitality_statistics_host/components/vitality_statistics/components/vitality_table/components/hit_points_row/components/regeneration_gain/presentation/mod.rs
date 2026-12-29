use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::StatisticFigure;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::vitality_statistics_host::components::vitality_statistics::components::vitality_table::components::condition_mark::RegenerationMark;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

pub(super) struct RegenerationGainPresentation {
    pub(super) text: String,
    pub(super) mark: Option<&'static str>,
    pub(super) condition: Option<&'static str>,
}

impl From<HitPointRegeneration> for RegenerationGainPresentation {
    fn from(value: HitPointRegeneration) -> Self {
        let figure = value.compose_figure_text();
        let regeneration_type = value.regeneration_type();
        let mark = RegenerationMark::resolve_condition(regeneration_type);
        let Some(mark) = mark else {
            return Self {
                text: figure,
                mark: None,
                condition: None,
            };
        };
        Self {
            text: figure,
            mark: Some(mark.icon()),
            condition: Some(mark.meaning()),
        }
    }
}
