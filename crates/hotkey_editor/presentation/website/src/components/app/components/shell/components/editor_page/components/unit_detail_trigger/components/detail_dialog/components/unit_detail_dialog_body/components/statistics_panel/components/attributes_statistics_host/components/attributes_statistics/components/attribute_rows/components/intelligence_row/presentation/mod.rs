use super::model::IntelligenceRowModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::hero::AttributeStatistic;
use hotkey_editor_application::statistics::hero::PrimaryAttribute;

pub(super) struct IntelligenceRowPresentation {
    pub(super) statistic: AttributeStatistic,
    pub(super) growth: Gain,
    pub(super) label: String,
}

pub(super) fn use_intelligence_row(props: &IntelligenceRowModel) -> IntelligenceRowPresentation {
    let statistic = props.statistic;
    let growth = statistic.growth();
    let attribute = PrimaryAttribute::Intelligence;
    let label = attribute.to_string();
    IntelligenceRowPresentation {
        statistic,
        growth,
        label,
    }
}

impl Layer for IntelligenceRowPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for IntelligenceRowPresentation {
    type Model = IntelligenceRowModel;
}
